use dioxus::prelude::*;
use meridian::{
    Profile, Result, browser,
    network::{self, Exit, Route},
    system::{self, Changes, Panel, Settings},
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
    pub monitoring: bool,
    pub busy: bool,
    pub message: Option<Result<String>>,
    pub show_ip: bool,
    pub share_city: bool,
    pub selected: Option<Profile>,
    pub manual: bool,
    pub zone: bool,
    pub locale: bool,
    pub remember: bool,
    pub pending: Option<Changes>,
    pub rules: Vec<Changes>,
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
            let snapshot = tokio::task::spawn_blocking(|| (network::route(), system::read())).await;
            if let Ok((route, settings)) = snapshot {
                let mut s = self.0.write();
                s.route = route;
                s.settings = settings;
                s.busy = false;
            } else {
                self.finish(Err("Could not read local settings.".into()));
            }
            loop {
                tokio::time::sleep(Duration::from_secs(15)).await;
                if !self.0.peek().monitoring
                    || self.0.peek().busy
                    || self.0.peek().pending.is_some()
                {
                    continue;
                }
                let Ok(route) = tokio::task::spawn_blocking(network::route).await else {
                    continue;
                };
                let mut s = self.0.write();
                if !s.monitoring || s.busy || s.pending.is_some() {
                    continue;
                }
                if s.route != route {
                    s.route = route;
                    s.clear_exit();
                    s.checked = None;
                }
                if s.tunnel()
                    && s.checked
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(180))
                {
                    drop(s);
                    self.check(true);
                }
            }
        });
    }

    pub fn monitor(mut self, on: bool) {
        self.0.write().monitoring = on;
        if on {
            self.check(true);
        } else {
            self.0.write().rules.clear();
            self.0.write().remember = false;
        }
    }

    pub fn check(mut self, automatic: bool) {
        if !self.start() {
            return;
        }
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || network::lookup(automatic))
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
                    let rule = s.rules.iter().find(|r| r.profile == exit.profile).copied();
                    let apply = changed && exit.route.tunnel && s.monitoring;
                    s.exit = Some(exit);
                    if apply && let Some(rule) = rule {
                        drop(s);
                        self.apply(rule, true);
                    }
                }
                other => {
                    s.clear_exit();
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
        let remember = !automatic && self.0.peek().monitoring && self.0.peek().remember;
        spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                if automatic && (expected.is_none() || network::route() != expected) {
                    return Err("Route changed. Automatic update skipped.".into());
                }
                if !automatic
                    && let Some(previous) = origin
                    && (network::route().as_ref() != Some(&previous.route)
                        || network::lookup(previous.route.tunnel)? != previous)
                {
                    return Err(
                        "IP location changed. Check your IP and review settings again.".into(),
                    );
                }
                changes.apply()
            })
            .await
            .unwrap_or_else(|_| Err("Update interrupted. Check system settings.".into()));
            if let Ok(settings) = tokio::task::spawn_blocking(system::read).await {
                self.0.write().settings = settings;
            }
            if result.is_ok() && remember {
                let mut s = self.0.write();
                s.rules.retain(|r| r.profile != changes.profile);
                s.rules.push(changes);
                s.remember = false;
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
        self.task(move || {
            if share {
                let fresh = network::lookup(true)?;
                if Some(&fresh) != previous.as_ref() {
                    return Err("VPN location changed. Check your IP again.".into());
                }
                browser::launch(Some(&fresh))
            } else {
                browser::launch(None)
            }
        });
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
