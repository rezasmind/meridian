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
}
pub const PAGES: [(Page, &str, &str); 4] = [
    (Page::Overview, "Overview", "layout-grid"),
    (Page::Network, "VPN & network", "network"),
    (Page::System, "System settings", "sliders-horizontal"),
    (Page::Browser, "Browser privacy", "shield-check"),
];

#[derive(Default, Clone, PartialEq)]
pub struct State {
    pub page: Page,
    pub route: Option<Route>,
    pub settings: Settings,
    pub exit: Option<Exit>,
    pub automation: Option<Automation>,
    pub setup: bool,
    pub draft: Automation,
    pub configuring: bool,
    pub syncing: bool,
    launch_pending: bool,
    launched: bool,
    pub busy: bool,
    pub message: Option<Result<String>>,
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

    fn ready(&self) -> bool {
        self.automation.is_some() && !self.setup && !self.busy && self.pending.is_none()
    }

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
        self.pending = None;
        self.message = None;
    }

    fn clear_exit(&mut self) {
        if !self.manual {
            self.selected = None;
        }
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

    pub fn init(mut self) {
        spawn(async move {
            let snapshot = tokio::task::spawn_blocking(|| {
                (network::route(), system::read(), preferences::load())
            })
            .await;
            if let Ok((route, settings, saved)) = snapshot {
                let mut s = self.0.write();
                s.route = route;
                s.settings = settings;
                s.busy = false;
                match saved {
                    Ok(Some(mode)) => s.activate(mode),
                    Ok(None) => s.setup = true,
                    Err(e) => {
                        s.setup = true;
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
                tokio::time::sleep(Duration::from_secs(15)).await;
                if !self.0.peek().ready() {
                    continue;
                }
                let Ok(route) = tokio::task::spawn_blocking(network::route).await else {
                    continue;
                };
                let mut s = self.0.write();
                if !s.ready() {
                    continue;
                }
                if s.route != route {
                    s.route = route;
                    s.clear_exit();
                    s.checked = None;
                }
                if s.route.is_some()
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
            s.activate(mode);
            if s.automation.is_some() {
                s.configuring = true;
                drop(s);
                self.check();
            } else {
                s.message = Some(Ok(
                    "Manual mode. Automatic checks and changes are off.".into()
                ));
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
            s.checked = Some(Instant::now());
            s.route = route;
            s.busy = false;
            match result {
                Ok(exit) if Some(&exit.route) == s.route.as_ref() => {
                    let changed = s
                        .exit
                        .as_ref()
                        .is_none_or(|e| e.ip != exit.ip || e.profile != exit.profile);
                    if changed {
                        s.clear_exit();
                        if !s.manual {
                            s.selected = Some(exit.profile);
                        }
                    }
                    let profile = exit.profile;
                    if changed {
                        s.share_city =
                            exit.route.tunnel && s.automation.is_some_and(|a| a.share_city);
                    }
                    s.exit = Some(exit);
                    if changed && let Some(a) = s.automation {
                        drop(s);
                        self.apply(
                            Changes {
                                profile,
                                zone: a.zone,
                                locale: a.locale,
                            },
                            true,
                        );
                    }
                }
                other => {
                    s.clear_exit();
                    s.configuring = false;
                    s.message = Some(Err(other
                        .err()
                        .unwrap_or_else(|| "Route changed. Check again.".into())));
                }
            }
        });
    }

    fn finish(mut self, result: Result<String>) {
        let mut s = self.0.write();
        s.busy = false;
        s.configuring = false;
        s.syncing = false;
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
            if let Ok(settings) = tokio::task::spawn_blocking(system::read).await {
                self.0.write().settings = settings;
            }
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
                let launch = tokio::task::spawn_blocking(move || {
                    if network::route().as_ref() != exit.as_ref().map(|e| &e.route) {
                        return Err("Connection changed. Start Firefox when ready.".into());
                    }
                    launch_browser(share, exit)
                })
                .await
                .unwrap_or_else(|_| Err("Firefox launch interrupted.".into()));
                self.0.write().launched = launch.is_ok();
                let applied = result.unwrap_or_default();
                self.finish(match launch {
                    Ok(v) => Ok(format!("{applied} {v}")),
                    Err(e) => Err(format!("{applied} {e}")),
                });
                return;
            }
            if automatic && self.0.peek().launched && self.0.peek().share_city {
                self.finish(
                    result.map(|v| format!("{v} Restart private Firefox to use the new city.")),
                );
                return;
            }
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
