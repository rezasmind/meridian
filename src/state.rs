use dioxus::prelude::*;
use meridian::{
    Profile, Result, browser,
    network::{self, Exit, Route},
    preferences::{self, Automation, Mode},
    system::{self, Changes, Outcome, Panel, Settings},
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Page {
    #[default]
    Overview,
    Network,
    System,
    Browser,
    Updates,
}
#[derive(Default, Clone, PartialEq)]
pub struct State {
    pub page: Page,
    pub tray_available: bool,
    pub tray_enabled: bool,
    pub original: Option<system::Original>,
    pub review_restore: bool,
    pub auto_updates: bool,
    pub checking_updates: bool,
    pub installing_update: bool,
    pub passwordless_tz: bool,
    pub update: Option<meridian::updates::Update>,
    pub update_status: Option<Result<String>>,
    next_update_check: Option<Instant>,
    pub route: Option<Route>,
    pub settings: Settings,
    pub exit: Option<Exit>,
    pub automation: Option<Automation>,
    pub setup: bool,
    pub draft: Automation,
    pub configuring: bool,
    pub syncing: bool,
    pub restoring: bool,
    launch_pending: bool,
    launched: bool,
    browser_city: Option<(f64, f64)>,
    pub busy: bool,
    pub message: Option<Result<String>>,
    pub show_iran: bool,
    pub iran_ip: Option<std::net::IpAddr>,
    pub show_ip: bool,
    pub share_city: bool,
    pub selected: Option<Profile>,
    pub manual: bool,
    pub zone: bool,
    pub locale: bool,
    pub pending: Option<Changes>,
    checked: Option<Instant>,
}

impl State {
    pub fn initial() -> Self {
        Self {
            busy: true,
            zone: true,
            ..Self::default()
        }
    }

    pub fn tunnel(&self) -> bool {
        self.route.as_ref().is_some_and(|r| r.tunnel)
    }

    pub fn waiting_for_vpn(&self) -> bool {
        self.automation.is_some_and(|a| a.vpn_only) && !self.tunnel()
    }

    fn ready(&self) -> bool {
        self.automation.is_some()
            && !self.setup
            && !self.busy
            && self.pending.is_none()
            && !self.review_restore
    }

    #[cfg(test)]
    pub fn edit_setup(&mut self) {
        self.draft = self.automation.unwrap_or_default();
        self.message = None;
        self.setup = true;
    }

    fn activate(&mut self, mode: Mode) {
        self.automation = match mode {
            Mode::Automatic(a) => Some(a),
            Mode::Manual => None,
        };
        self.setup = false;
        self.busy = false;
        self.pending = None;
        self.manual = false;
        self.clear_exit();
        self.checked = None;
        self.launch_pending = !self.launched && self.automation.is_some_and(|a| a.firefox);
    }

    pub fn visit(&mut self, page: Page) {
        self.page = page;
        self.review_restore = false;
        self.pending = None;
        self.message = None;
    }

    fn accept_exit(&mut self, exit: Exit) -> Option<Changes> {
        let profile = exit.profile;
        if self
            .exit
            .as_ref()
            .is_none_or(|e| e.ip != exit.ip || e.profile != profile || e.route != exit.route)
        {
            self.clear_exit();
            if !self.manual {
                self.selected = Some(profile);
            }
            self.share_city = exit.route.tunnel && self.automation.is_some_and(|a| a.share_city);
        }
        self.exit = Some(exit);
        // The OS can reset settings even when the exit stays the same.
        self.automation.map(|a| Changes {
            profile,
            zone: a.zone,
            locale: a.locale,
        })
    }

    fn clear_exit(&mut self) {
        if !self.manual {
            self.selected = None;
        }
        self.iran_ip = None;
        self.exit = None;
        self.show_ip = false;
        self.share_city = false;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Controller(pub Signal<State>);

impl Controller {
    fn start(mut self) -> bool {
        let mut s = self.0.write();
        if s.busy || s.pending.is_some() {
            return false;
        }
        s.busy = true;
        s.message = None;
        true
    }

    pub fn check_updates(mut self) {
        let vpn_only = {
            let mut s = self.0.write();
            if s.checking_updates {
                return;
            }
            s.checking_updates = true;
            s.update_status = None;
            s.automation.is_some_and(|a| a.vpn_only)
        };
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || meridian::updates::check(vpn_only))
                .await
                .unwrap_or_else(|_| Err("Update check interrupted.".into()));
            let mut s = self.0.write();
            s.checking_updates = false;
            let delay = if result.is_ok() { 86400 } else { 3600 };
            s.next_update_check = Some(Instant::now() + Duration::from_secs(delay));
            s.update_status = Some(result.map(|update| {
                let message = match &update {
                    Some(u) => format!("Meridian {} is available.", u.tag()),
                    None => "You’re up to date.".into(),
                };
                s.update = update;
                message
            }));
        });
    }

    pub fn enable_updates(mut self, enabled: bool) {
        if let Err(e) = meridian::updates::save(enabled) {
            self.0.write().update_status = Some(Err(e));
            return;
        }
        self.0.write().auto_updates = enabled;
        if enabled && !self.0.peek().waiting_for_vpn() {
            self.check_updates();
        }
    }

    pub fn open_update(self, download: bool) {
        let update = self.0.peek().update.clone();
        if let Some(update) = update {
            self.task(move || {
                update.open(download)?;
                Ok("Opened GitHub in your browser.".into())
            });
        }
    }

    pub fn install_update(mut self) {
        let (update, vpn_only) = {
            let mut s = self.0.write();
            if s.installing_update {
                return;
            }
            let Some(update) = s.update.clone() else {
                return;
            };
            s.installing_update = true;
            s.update_status = Some(Ok("Downloading & verifying SHA-256…".into()));
            (update, s.automation.is_some_and(|a| a.vpn_only))
        };
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || update.install(vpn_only))
                .await
                .unwrap_or_else(|_| Err("In-app update interrupted.".into()));
            match result {
                Ok(msg) => {
                    self.0.write().update_status = Some(Ok(msg));
                    tokio::time::sleep(Duration::from_millis(450)).await;
                    std::process::exit(0);
                }
                Err(e) => {
                    let mut s = self.0.write();
                    s.installing_update = false;
                    s.update_status = Some(Err(e));
                }
            }
        });
    }

    #[cfg(target_os = "macos")]
    pub fn set_passwordless(mut self, enable: bool) {
        if !self.start() {
            return;
        }
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                let outcome = if enable {
                    system::install_passwordless()
                } else {
                    system::remove_passwordless()
                };
                (outcome, system::passwordless_enabled())
            })
            .await
            .unwrap_or_else(|_| (Err("Helper setup interrupted.".into()), false));
            self.0.write().passwordless_tz = result.1;
            self.finish(result.0);
        });
    }

    pub fn init(mut self) {
        spawn(async move {
            let snapshot = tokio::task::spawn_blocking(|| {
                #[cfg(target_os = "macos")]
                let pwless = system::passwordless_enabled();
                #[cfg(not(target_os = "macos"))]
                let pwless = false;
                (
                    network::route(),
                    system::read(),
                    preferences::load(),
                    preferences::load_profile(),
                    meridian::updates::automatic(),
                    system::original(),
                    pwless,
                )
            })
            .await;
            if let Ok((route, settings, saved, profile, updates, original, pwless)) = snapshot {
                let mut s = self.0.write();
                s.route = route;
                s.settings = settings;
                s.draft = profile;
                s.passwordless_tz = pwless;
                s.busy = false;
                match original {
                    Ok(value) => s.original = value,
                    Err(e) => s.message = Some(Err(e)),
                }
                match updates {
                    Ok(enabled) => s.auto_updates = enabled,
                    Err(e) => s.update_status = Some(Err(e)),
                }
                match saved {
                    Ok(Some(mode)) => {
                        if let Mode::Automatic(a) = mode {
                            s.draft = a;
                        }
                        s.activate(mode);
                    }
                    Ok(None) => s.activate(Mode::Manual),
                    Err(e) => {
                        s.activate(Mode::Manual);
                        s.message = Some(Err(e));
                    }
                }
                let start = s.automation.is_some();
                drop(s);
                if start {
                    self.check();
                }
            } else {
                self.finish(Err("Could not read local settings.".into()));
            }
            loop {
                let due = {
                    let s = self.0.peek();
                    s.auto_updates
                        && !s.setup
                        && !s.checking_updates
                        && !s.waiting_for_vpn()
                        && s.next_update_check.is_none_or(|t| t <= Instant::now())
                };
                if due {
                    self.check_updates();
                }
                tokio::time::sleep(Duration::from_secs(15)).await;
                if self.0.peek().busy || self.0.peek().setup {
                    continue;
                }
                let Ok(route) = tokio::task::spawn_blocking(network::route).await else {
                    continue;
                };
                let mut s = self.0.write();
                if s.busy || s.setup || s.pending.is_some() || s.review_restore {
                    continue;
                }
                if s.route != route {
                    if s.tunnel() && !route.as_ref().is_some_and(|r| r.tunnel) {
                        s.message = Some(Ok("VPN disconnected. Previous IP cleared.".into()));
                    }
                    s.route = route;
                    s.clear_exit();
                    s.checked = None;
                }
                if s.ready()
                    && s.route.is_some()
                    && (s.tunnel() || s.automation.is_some_and(|a| !a.vpn_only))
                    && s.checked
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(180))
                {
                    drop(s);
                    self.check();
                }
            }
        });
    }

    pub fn toggle_master(mut self, on: bool) {
        if on {
            let mut profile = self.0.peek().draft;
            if !profile.zone && !profile.locale {
                profile.zone = true;
                profile.locale = true;
                self.0.write().draft = profile;
            }
            self.choose(Mode::Automatic(profile));
            return;
        }
        if !self.start() {
            return;
        }
        let original = self.0.peek().original.clone();
        self.0.write().restoring = original.is_some();
        self.0.write().syncing = original.is_some();
        spawn(async move {
            let saved = tokio::task::spawn_blocking(|| preferences::save(Mode::Manual))
                .await
                .unwrap_or_else(|_| Err("Saving preferences was interrupted.".into()));
            if let Err(e) = saved {
                self.finish(Err(e));
                return;
            }
            {
                let mut s = self.0.write();
                s.activate(Mode::Manual);
                s.busy = original.is_some();
                s.restoring = original.is_some();
                s.syncing = original.is_some();
            }
            if let Some(original) = original {
                let result = tokio::task::spawn_blocking(move || original.restore())
                    .await
                    .unwrap_or_else(|_| Err("Restore interrupted. Check system settings.".into()));
                self.reload_settings().await;
                self.finish(result);
            } else {
                self.finish(Ok("Meridian is off · Back to normal.".into()));
            }
        });
    }

    pub fn allow_direct_now(mut self) {
        let mut profile = self.0.peek().draft;
        profile.vpn_only = false;
        if !profile.zone && !profile.locale {
            profile.zone = true;
            profile.locale = true;
        }
        self.0.write().draft = profile;
        self.choose(Mode::Automatic(profile));
    }

    pub fn update_pref(mut self, profile: Automation) {
        let active = self.0.peek().automation.is_some();
        self.0.write().draft = profile;
        if active && (profile.zone || profile.locale) {
            self.choose(Mode::Automatic(profile));
        } else {
            spawn(async move {
                let _ = tokio::task::spawn_blocking(move || preferences::save_profile(profile)).await;
            });
        }
    }

    pub fn choose(mut self, mode: Mode) {
        if !self.start() {
            return;
        }
        spawn(async move {
            let saved = tokio::task::spawn_blocking(move || preferences::save(mode))
                .await
                .unwrap_or_else(|_| Err("Saving preferences was interrupted.".into()));
            if let Err(e) = saved {
                self.finish(Err(e));
                return;
            }
            let mut s = self.0.write();
            if let Mode::Automatic(a) = mode {
                s.draft = a;
            }
            s.activate(mode);
            if s.automation.is_some() {
                drop(s);
                self.check();
            } else {
                s.message = Some(Ok(
                    "Meridian is off. Automatic checks and changes are paused.".into(),
                ));
            }
        });
    }

    pub fn check_iran(mut self) {
        if !self.start() {
            return;
        }
        self.0.write().iran_ip = None;
        spawn(async move {
            let result = tokio::task::spawn_blocking(network::iran_ip)
                .await
                .unwrap_or_else(|_| Err("IP check interrupted.".into()));
            let mut s = self.0.write();
            s.busy = false;
            match result {
                Ok((route, ip)) => {
                    if s.route.as_ref() != Some(&route) {
                        s.clear_exit();
                        s.route = Some(route);
                        s.checked = None;
                    }
                    s.iran_ip = Some(ip);
                    s.show_iran = false;
                }
                Err(e) => s.message = Some(Err(e)),
            }
        });
    }

    pub fn check(mut self) {
        if !self.start() {
            return;
        }
        spawn(async move {
            let vpn_only = self.0.peek().automation.is_some_and(|a| a.vpn_only);
            let result = tokio::task::spawn_blocking(move || network::lookup(vpn_only))
                .await
                .unwrap_or_else(|_| Err("IP lookup interrupted.".into()));
            let route = tokio::task::spawn_blocking(network::route)
                .await
                .unwrap_or_default();
            let mut s = self.0.write();
            if s.route != route {
                s.clear_exit();
            }
            s.checked = (s.route == route).then(Instant::now);
            s.route = route;
            s.busy = false;
            match result {
                Ok(exit) if Some(&exit.route) == s.route.as_ref() => {
                    s.checked = Some(Instant::now());
                    if let Some(changes) = s.accept_exit(exit) {
                        drop(s);
                        self.apply(changes, true);
                    }
                }
                other => {
                    s.clear_exit();
                    s.configuring = false;
                    if s.waiting_for_vpn() {
                        s.message = Some(Ok(
                            "VPN only is on. Checks will resume when the tunnel returns.".into(),
                        ));
                    } else {
                        s.message = Some(Err(other
                            .err()
                            .unwrap_or_else(|| "Route changed. Check again.".into())));
                    }
                }
            }
        });
    }

    fn finish(mut self, result: Result<String>) {
        let mut s = self.0.write();
        s.busy = false;
        s.configuring = false;
        s.syncing = false;
        s.restoring = false;
        s.message = Some(result);
    }

    pub fn refresh(mut self) {
        if !self.start() {
            return;
        }
        spawn(async move {
            if let Ok((route, settings)) =
                tokio::task::spawn_blocking(|| (network::route(), system::read())).await
            {
                let mut s = self.0.write();
                if s.route != route {
                    s.clear_exit();
                    s.checked = None;
                }
                s.route = route;
                s.settings = settings;
                s.busy = false;
                s.message = Some(Ok("Local settings refreshed.".into()));
            } else {
                self.finish(Err("Refresh interrupted.".into()));
            }
        });
    }

    pub fn apply(mut self, changes: Changes, automatic: bool) {
        self.0.write().pending = None;
        if !self.start() {
            return;
        }
        let expected = self.0.peek().route.clone();
        let origin = if self.0.peek().manual {
            None
        } else {
            self.0.peek().exit.clone()
        };
        self.0.write().syncing = true;
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                if automatic && expected.is_none() {
                    return Ok(Outcome::RouteChanged);
                }
                if !automatic
                    && let Some(previous) = origin.as_ref()
                    && (network::route().as_ref() != Some(&previous.route)
                        || network::lookup(previous.route.tunnel)? != *previous)
                {
                    return Err(
                        "IP location changed. Check your IP and review settings again.".into(),
                    );
                }
                changes.apply(if automatic || origin.is_some() {
                    expected.as_ref()
                } else {
                    None
                })
            })
            .await
            .unwrap_or_else(|_| Err("Update interrupted. Check system settings.".into()));
            self.reload_settings().await;
            let result = match result {
                Ok(Outcome::Confirmed(message)) => Ok(message),
                Ok(Outcome::RouteChanged) => {
                    self.0.write().clear_exit();
                    self.0.write().checked = None;
                    self.finish(Err(
                        "Network changed during setup. Waiting for a fresh IP check.".into(),
                    ));
                    return;
                }
                Err(e) => Err(e),
            };
            if automatic && let Err(error) = &result {
                // Don't keep asking for authorization after a denial or partial write.
                let saved = tokio::task::spawn_blocking(|| preferences::save(Mode::Manual)).await;
                self.0.write().activate(Mode::Manual);
                let note = if matches!(saved, Ok(Ok(()))) {
                    "Automatic changes stopped."
                } else {
                    "Paused for this session. Could not save manual mode."
                };
                self.finish(Err(format!("{note} {error}")));
                return;
            }
            if automatic && self.0.peek().launch_pending {
                self.0.write().launch_pending = false;
                self.0.write().syncing = false;
                let exit = self.0.peek().exit.clone();
                let share = self.0.peek().share_city;
                let city = exit
                    .as_ref()
                    .filter(|_| share)
                    .map(|e| (e.latitude, e.longitude));
                let launch = tokio::task::spawn_blocking(move || {
                    if network::route().as_ref() != exit.as_ref().map(|e| &e.route) {
                        return Err("Connection changed. Start Firefox when ready.".into());
                    }
                    launch_browser(share, exit)
                })
                .await
                .unwrap_or_else(|_| Err("Firefox launch interrupted.".into()));
                self.0.write().launched = launch.is_ok();
                self.0.write().browser_city = city;
                let applied = result.unwrap_or_default();
                self.finish(match launch {
                    Ok(v) => Ok(format!("{applied} {v}")),
                    Err(e) => Err(format!("{applied} {e}")),
                });
                return;
            }
            let city_changed = {
                let s = self.0.peek();
                s.launched
                    && s.share_city
                    && s.exit
                        .as_ref()
                        .is_some_and(|e| s.browser_city != Some((e.latitude, e.longitude)))
            };
            if automatic && city_changed {
                self.finish(
                    result.map(|v| format!("{v} Restart private Firefox to use the new city.")),
                );
                return;
            }
            self.finish(result);
        });
    }

    async fn reload_settings(mut self) {
        if let Ok((settings, original)) =
            tokio::task::spawn_blocking(|| (system::read(), system::original())).await
        {
            let mut s = self.0.write();
            s.settings = settings;
            s.original = original.unwrap_or_default();
        }
    }

    pub fn restore(mut self) {
        let Some(original) = self.0.peek().original.clone() else {
            return;
        };
        if !self.start() {
            return;
        }
        self.0.write().syncing = true;
        spawn(async move {
            let saved = tokio::task::spawn_blocking(|| preferences::save(Mode::Manual)).await;
            if !matches!(saved, Ok(Ok(()))) {
                self.finish(Err("Cannot pause automation. Nothing restored.".into()));
                return;
            }
            {
                let mut s = self.0.write();
                s.activate(Mode::Manual);
                s.busy = true;
                s.review_restore = false;
            }
            let result = tokio::task::spawn_blocking(move || original.restore())
                .await
                .unwrap_or_else(|_| Err("Restore interrupted. Check system settings.".into()));
            self.reload_settings().await;
            self.finish(result);
        });
    }

    pub fn open(self, panel: Panel) {
        self.task(move || system::open(panel).map(|_| "Requested system settings.".into()));
    }

    #[cfg(target_os = "macos")]
    pub fn export(self) {
        let exit = self.0.peek().exit.clone();
        if let Some(exit) = exit {
            self.task(move || system::export_gpx(exit));
        }
    }

    pub fn firefox(self) {
        let share = self.0.peek().share_city;
        let previous = self.0.peek().exit.clone();
        self.task(move || launch_browser(share, previous));
    }

    fn task(self, f: impl FnOnce() -> Result<String> + Send + 'static) {
        if !self.start() {
            return;
        }
        spawn(async move {
            self.finish(
                tokio::task::spawn_blocking(f)
                    .await
                    .unwrap_or_else(|_| Err("Action interrupted.".into())),
            );
        });
    }
}

fn launch_browser(share: bool, previous: Option<Exit>) -> Result<String> {
    if !share {
        return browser::launch(None);
    }
    let fresh = network::lookup(true)?;
    if Some(&fresh) != previous.as_ref() {
        return Err("VPN location changed. Check your IP again.".into());
    }
    browser::launch(Some(&fresh))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_exit_still_reconciles_enabled_settings() {
        let mut s = State::default();
        let exit = Exit {
            ip: "203.0.113.1".parse().unwrap(),
            city: "Test".into(),
            profile: meridian::profiles().next().unwrap(),
            latitude: 0.,
            longitude: 0.,
            route: Route {
                interface: "utun1".into(),
                source: "10.0.0.1".parse().unwrap(),
                tunnel: true,
            },
        };
        s.activate(Mode::Automatic(Automation {
            locale: false,
            ..Automation::default()
        }));
        s.accept_exit(exit.clone()).unwrap();
        let changes = s.accept_exit(exit.clone()).unwrap();
        assert!(changes.zone && !changes.locale);
        assert!(changes.profile == exit.profile);
        s.activate(Mode::Manual);
        assert!(s.accept_exit(exit).is_none());
    }

    #[test]
    fn new_setup_waits_for_vpn_and_preserves_explicit_direct_opt_in() {
        let mut s = State::default();
        s.edit_setup();
        assert!(s.draft.vpn_only);
        s.draft.vpn_only = false;
        s.activate(Mode::Automatic(s.draft));
        s.edit_setup();
        assert!(!s.draft.vpn_only);
    }
}
