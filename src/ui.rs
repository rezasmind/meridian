use crate::{components::*, state::*};
use dioxus::prelude::*;
use meridian::{
    profiles,
    system::{Changes, Panel},
};

const OS: &str = if cfg!(target_os = "macos") {
    "macOS"
} else if cfg!(windows) {
    "Windows"
} else {
    "Linux"
};

const SETTINGS_TABS: [(Page, &str, &str); 4] = [
    (Page::System, "System", "sliders-horizontal"),
    (Page::Network, "Network", "network"),
    (Page::Browser, "Browser", "shield-check"),
    (Page::Updates, "Updates", "refresh-cw"),
];

pub fn app() -> Element {
    #[allow(unused_mut)]
    let mut state = use_signal(State::initial);
    let c = Controller(state);
    crate::tray::use_tray(c);
    #[cfg(target_os = "macos")]
    dioxus::desktop::use_wry_event_handler(move |event, _| {
        use dioxus::desktop::tao::event::{Event, WindowEvent};
        if matches!(
            event,
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            }
        ) {
            drop(state.write());
        }
    });
    use_hook(move || c.init());

    let s = state();
    let progress = if s.restoring {
        "Restoring original settings…"
    } else if s.syncing {
        "Applying settings · Check for a system prompt"
    } else {
        "Checking your public IP…"
    };

    rsx! {
        style { {include_str!("../assets/style.css")} }
        div { dangerous_inner_html: include_str!("../assets/icons.svg") }
        if cfg!(target_os = "macos") {
            div {
                class: "window-grip", aria_hidden: "true",
                onmousedown: move |event| {
                    if event.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary) {
                        dioxus::desktop::window().drag();
                    }
                },
            }
        }
        if s.busy && s.settings.zone.is_empty() {
            div { class: "loading", role: "status",
                Icon { name: "compass" }
                "Reading device settings…"
            }
        } else if s.page == Page::Overview {
            {globe_home(c, &s, progress)}
        } else {
            {settings_shell(c, &s, progress)}
        }
    }
}

fn globe_home(c: Controller, s: &State, progress: &'static str) -> Element {
    let mut state = c.0;
    let is_on = s.automation.is_some();
    let waiting = s.waiting_for_vpn();
    let mode_attr = if s.busy {
        "busy"
    } else if waiting {
        "waiting"
    } else if is_on {
        "on"
    } else {
        "off"
    };

    let (lat_attr, lon_attr) = match &s.exit {
        Some(e) if is_on => (format!("{:.4}", e.latitude), format!("{:.4}", e.longitude)),
        _ => (String::new(), String::new()),
    };

    let route_label = if s.tunnel() {
        format!(
            "VPN · {}",
            s.route.as_ref().map_or("tunnel", |r| r.interface.as_str())
        )
    } else if let Some(r) = &s.route {
        format!("Direct · {}", r.interface)
    } else {
        "Offline".into()
    };

    let eyebrow = if s.restoring {
        "RESTORING NORMAL"
    } else if s.busy {
        if s.syncing {
            "SYNCING IDENTITY"
        } else {
            "SCANNING NETWORK"
        }
    } else if waiting {
        "WAITING FOR VPN"
    } else if is_on && s.exit.is_some() {
        "PROTECTED · SYNCED"
    } else if is_on {
        "ACTIVE · MONITORING"
    } else {
        "STANDBY · NORMAL"
    };

    let headline = if s.restoring {
        "Returning to normal".to_owned()
    } else if is_on {
        if let Some(e) = &s.exit {
            if e.city.is_empty() {
                e.profile.country.to_string()
            } else {
                format!("{}, {}", e.city, e.profile.country)
            }
        } else if waiting {
            "Connect your VPN".to_owned()
        } else {
            "Locating exit…".to_owned()
        }
    } else {
        "Meridian".to_owned()
    };

    let orb_caption = if s.restoring {
        "Restoring…"
    } else if s.busy {
        if s.syncing { "Applying…" } else { "Checking…" }
    } else if is_on {
        "ON · Tap to restore normal"
    } else {
        "OFF · Tap to sync to IP"
    };

    let orb_aria = if is_on {
        "Turn Meridian off and restore original settings"
    } else {
        "Turn Meridian on and automatically sync to IP"
    };
    let route_cls = if s.tunnel() {
        "route-chip mint"
    } else {
        "route-chip"
    };
    let ip_aria = if s.show_ip {
        "Hide IP address"
    } else {
        "Show IP address"
    };
    let eye_icon = if s.show_ip { "eye-off" } else { "eye" };

    rsx! {
        div { class: "stage stage-{mode_attr}",
            canvas {
                id: "meridian-globe",
                class: "globe-canvas",
                "aria-hidden": "true",
                "data-mode": "{mode_attr}",
                "data-lat": "{lat_attr}",
                "data-lon": "{lon_attr}",
            }

            div { class: "topbar",
                div { class: "brand-pill",
                    svg { view_box: "0 0 40 40", fill: "none", "aria-hidden": "true", class: "mark",
                        circle { cx:"20", cy:"20", r:"15", stroke:"#b89fff", stroke_width:"2.8" }
                        ellipse { cx:"20", cy:"20", rx:"7", ry:"15", transform:"rotate(33 20 20)", stroke:"#d6cbff", stroke_width:"2.3" }
                        path { d:"M2 28 Q18 27 38 11", stroke:"#6cf0c8", stroke_width:"2.8", stroke_linecap:"round" }
                    }
                    span { class: "brand-name", "Meridian" }
                    span { class: route_cls,
                        i {}
                        "{route_label}"
                    }
                }
                div { class: "top-actions",
                    if let Some(u) = &s.update {
                        button {
                            r#type: "button",
                            class: "update-pill",
                            onclick: move |_| state.write().visit(Page::Updates),
                            span { class: "pill-dot" }
                            "Update {u.tag()}"
                        }
                    }
                    button {
                        r#type: "button",
                        class: "icon-glass",
                        aria_label: "Open settings",
                        title: "Settings",
                        onclick: move |_| state.write().visit(Page::System),
                        Icon { name: "sliders-horizontal" }
                        if s.update.is_some() {
                            span { class: "dot-ping", aria_label: "Update available" }
                        }
                    }
                }
            }

            if let Some(message) = s.message.as_ref() {
                div { class: if message.is_ok() { "toast" } else { "toast error" }, role: "status",
                    Icon { name: "info" }
                    span { {match message { Ok(t) | Err(t) => t.clone() }} }
                    Button { class: "plain", aria_label: "Dismiss", onclick: move |_| state.write().message = None, Icon { name: "x" } }
                }
            }

            div { class: "stage-center",
                div { class: "eyebrow eyebrow-{mode_attr}",
                    span { class: "eyebrow-dot" }
                    "{eyebrow}"
                }
                h1 { class: "hero-title", title: "{headline}", "{headline}" }

                if is_on {
                    if let Some(exit) = &s.exit {
                        div { class: "meta-row",
                            span { class: "meta-chip", Icon { name: "clock-3" } "{s.settings.zone}" }
                            span { class: "meta-chip", Icon { name: "languages" } "{s.settings.locale}" }
                            button {
                                r#type: "button",
                                class: "meta-chip ip-chip",
                                aria_label: ip_aria,
                                onclick: move |_| state.write().show_ip = !state().show_ip,
                                Icon { name: eye_icon }
                                if s.show_ip { "{exit.ip}" } else { "•••.•••.•••.•••" }
                            }
                        }
                    } else if waiting {
                        div { class: "subcopy",
                            "Waiting for a VPN tunnel · "
                            button {
                                r#type: "button",
                                class: "inline-action",
                                disabled: s.busy,
                                onclick: move |_| c.allow_direct_now(),
                                "Check direct IP"
                            }
                        }
                    } else {
                        div { class: "subcopy", "{progress}" }
                    }
                } else {
                    div { class: "subcopy",
                        if s.restoring {
                            "{progress}"
                        } else {
                            "{s.settings.zone}  ·  {s.settings.locale}"
                        }
                    }
                }

                div { class: "orb-area",
                    div { class: "orb-wrap orb-{mode_attr}",
                        span { class: "orb-aura", "aria-hidden": "true" }
                        span { class: "orb-wave w1", "aria-hidden": "true" }
                        span { class: "orb-wave w2", "aria-hidden": "true" }
                        span { class: "orb-ring", "aria-hidden": "true" }
                        button {
                            r#type: "button",
                            class: "orb-btn",
                            disabled: s.busy,
                            aria_pressed: "{is_on}",
                            aria_label: "{orb_aria}",
                            onclick: move |_| c.toggle_master(!is_on),
                            Icon { name: "power" }
                        }
                    }
                    div { class: "orb-caption", "{orb_caption}" }
                }
            }
        }
    }
}

fn settings_shell(c: Controller, s: &State, progress: &'static str) -> Element {
    let mut state = c.0;
    rsx! {
        div { class: "settings-view",
            div { class: "settings-header",
                button {
                    r#type: "button",
                    class: "back-btn",
                    onclick: move |_| state.write().visit(Page::Overview),
                    Icon { name: "arrow-left" }
                    "Globe"
                }
                nav { class: "pill-tabs",
                    for (page, label, icon) in SETTINGS_TABS {
                        button {
                            r#type: "button",
                            class: if page == s.page { "tab active" } else { "tab" },
                            onclick: move |_| state.write().visit(page),
                            Icon { name: icon }
                            "{label}"
                            if page == Page::Updates && s.update.is_some() {
                                span { class: "update-dot", aria_label: "Update available", "●" }
                            }
                        }
                    }
                }
                Button { class: "square", disabled: s.busy, aria_label: "Refresh local settings", onclick: move |_| c.refresh(), Icon { name: "refresh-cw" } }
            }
            main { class: "settings-main",
                if let Some(message) = s.message.as_ref() {
                    div { class: if message.is_ok() { "notice" } else { "notice error" }, role: "status",
                        Icon { name: "info" }
                        span { {match message { Ok(t) | Err(t) => t.clone() }} }
                        Button { class: "plain", aria_label: "Dismiss", onclick: move |_| state.write().message = None, Icon { name: "x" } }
                    }
                }
                if s.busy { div { class: "progress", role: "status", "{progress}" } }
                match s.page {
                    Page::System => system(c, s),
                    Page::Network => network(c, s),
                    Page::Browser => browser(c, s),
                    Page::Updates => updates(c, s),
                    Page::Overview => rsx! {},
                }
            }
        }
    }
}

fn direct_ip(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    rsx! {
        if !s.tunnel() && s.route.is_some() {
            section { class: "card",
                div { class: "line",
                    div {
                        strong { "Direct IP · Iran" }
                        small { "One check shares your IP with api.ipmyp.ir using system DNS. No settings change." }
                        if let Some(ip) = s.iran_ip {
                            Button { class: "plain link", onclick: move |_| state.write().show_iran = !state().show_iran,
                                if s.show_iran { "{ip} · Hide" } else { "Reveal IP" }
                            }
                        }
                    }
                    Button { class: "secondary", disabled: s.busy, onclick: move |_| c.check_iran(), "Check via IPMYP" }
                }
            }
        }
    }
}

fn location_status() -> &'static str {
    #[cfg(target_os = "macos")]
    return crate::location::status();
    #[cfg(not(target_os = "macos"))]
    "Review in system settings"
}

fn setting(c: Controller, panel: Panel, icon: &'static str, name: &str, value: &str) -> Element {
    rsx! {
        button { class: "setting", onclick: move |_| c.open(panel),
            span { class: "tile", Icon { name: icon } }
            span { strong { "{name}" } small { "{value}" } }
            Icon { name: "arrow-up-right" }
        }
    }
}

fn network(c: Controller, s: &State) -> Element {
    let a = s.draft;
    let badge = if s.tunnel() { "mint" } else { "neutral" };
    let route_status = if s.tunnel() {
        format!(
            "VPN tunnel · {}",
            s.route.as_ref().map_or("active", |r| r.interface.as_str())
        )
    } else if let Some(r) = &s.route {
        format!("Direct route · {}", r.interface)
    } else {
        "Offline".into()
    };
    rsx! {
        section { class: "card",
            div { class: "card-title",
                h3 { "Active network" }
                Badge { class: badge, i {} "{route_status}" }
            }
            div { class: "line",
                div {
                    strong { "VPN only" }
                    small { if a.vpn_only { "Wait for a VPN tunnel before checking your IP or syncing." } else { "Check both direct connections and VPN tunnels." } }
                }
                Switch {
                    checked: a.vpn_only,
                    disabled: s.busy,
                    aria_label: "VPN only",
                    onchange: move |v| {
                        let mut next = a;
                        next.vpn_only = v;
                        c.update_pref(next);
                    }
                }
            }
            div { class: "line",
                div {
                    strong { "Recheck public IP" }
                    small { "Runs via ipwho.is over Cloudflare DNS-over-HTTPS." }
                }
                Button { class: "secondary", disabled: s.busy, onclick: move |_| c.check(), Icon { name: "refresh-cw" } "Check now" }
            }
        }
        {direct_ip(c, s)}
        section { class: "card",
            h3 { "Network controls" }
            {setting(c, Panel::Vpn, "network", "VPN connections", "Connect or disconnect with your VPN provider")}
            {setting(c, Panel::Network, "wifi", "Network & DNS", "Review adapters, DNS servers and routes")}
            p { class: "fine", "Tunnel detection uses the IPv4 route to 1.1.1.1. Lookups use Cloudflare DNS over HTTPS and share your public IP with ipwho.is." }
        }
    }
}

fn summary(change: Changes) -> String {
    let mut values = Vec::new();
    if change.zone {
        values.push(change.profile.zone.to_string());
    }
    if change.locale {
        values.push(change.profile.locale.into());
    }
    values.join("  /  ")
}

fn updates(c: Controller, s: &State) -> Element {
    let current = meridian::updates::CURRENT;
    let waiting = s.waiting_for_vpn();
    rsx! {
        section { class: "card detail",
            div { class: "card-title",
                h3 { "Meridian v{current}" }
                Badge { class: "neutral", "{OS}" }
            }
            div { class: "line",
                div { role: "status",
                    strong { "Stable releases" }
                    small {
                        if s.checking_updates { "Checking GitHub…" }
                        else if waiting { "Waiting for a VPN tunnel." }
                        else if let Some(result) = &s.update_status {
                            {match result { Ok(text) | Err(text) => text.clone() }}
                        } else { "Check GitHub for a newer version." }
                    }
                }
                Button { class: "secondary", disabled: s.checking_updates || waiting,
                    onclick: move |_| c.check_updates(), "Check now"
                }
            }
            if let Some(update) = &s.update {
                div { class: "line",
                    div {
                        strong { "Meridian {update.tag()}" }
                        if s.installing_update {
                            small { "Downloading, verifying SHA-256 and preparing restart…" }
                        } else if let Some(file) = update.package() {
                            small { "{file} · Verified automatically with SHA-256" }
                        } else {
                            small { "No matching package. Review the available builds on GitHub." }
                        }
                    }
                    if update.can_install() {
                        Button {
                            disabled: s.installing_update || s.busy || waiting,
                            onclick: move |_| c.install_update(),
                            if s.installing_update { "Updating…" } else { "Update & restart" }
                        }
                    } else if update.package().is_some() {
                        Button { disabled: s.busy || waiting, onclick: move |_| c.open_update(true), "Download" }
                    }
                }
                Button { class: "plain link", disabled: s.installing_update || s.busy || waiting, onclick: move |_| c.open_update(false),
                    "Release notes & checksums" Icon { name: "arrow-up-right" }
                }
                p { class: "fine", "In-app updates download over HTTPS, verify the SHA-256 digest against SHA256SUMS, swap the app atomically and relaunch automatically." }
            }
        }
        section { class: "card",
            div { class: "line",
                div { strong { "Automatic update checks" }
                    small { "Check at launch and every 24 hours while Meridian is open." }
                }
                Switch { checked: s.auto_updates, aria_label: "Automatic update checks",
                    onchange: move |enabled| c.enable_updates(enabled)
                }
            }
            p { class: "fine", "Checks contact GitHub and Cloudflare DNS. VPN-only mode applies while enabled." }
        }
    }
}

fn system(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    let a = s.draft;
    if let Some(change) = s.pending {
        let changes = summary(change);
        return rsx! {
            section { class: "card detail",
                h3 { "Confirm system changes" }
                p { "Current settings are {s.settings.zone} and {s.settings.locale}." }
                if !s.manual { p { "Meridian will recheck this IP location via ipwho.is before applying." } }
                div { class: "line", strong { "{change.profile.country}" } span { "{changes}" } }
                p { "These settings persist until you toggle Meridian off or restore them. The OS may ask for authorization." }
                div { class: "actions",
                    Button { onclick: move |_| c.apply(change, false), "Apply changes" }
                    Button { class: "secondary", onclick: move |_| state.write().pending = None, "Cancel" }
                }
            }
        };
    }
    if s.review_restore {
        return rsx! {
            section { class: "card detail",
                h3 { "Restore original settings" }
                if let Some(original) = &s.original {
                    p { "Restores the values saved before Meridian changed them and switches Meridian off." }
                    if let Some(zone) = &original.zone { div { class: "line", strong { "Time zone" } span { "{zone}" } } }
                    if let Some(locale) = &original.locale { div { class: "line", strong { "Locale" } span { "{locale}" } } }
                    if let Some(region) = original.region { div { class: "line", strong { "Home region ID" } span { "{region}" } } }
                    div { class: "actions",
                        Button { disabled: s.busy, onclick: move |_| c.restore(), "Restore and turn off" }
                        Button { class: "secondary", disabled: s.busy, onclick: move |_| state.write().review_restore = false, "Back" }
                    }
                } else {
                    p { "No saved settings to restore right now. Meridian automatically saves your original values before making changes." }
                    Button { class: "secondary", disabled: s.busy, onclick: move |_| state.write().review_restore = false, "Back" }
                }
            }
        };
    }
    let choices = available_profiles();
    let current = s.selected.map_or(String::new(), |p| p.zone.to_string());
    let locale = s.selected.map_or("Choose a location first", |p| p.locale);
    let exit = s.exit.as_ref().map(|e| e.profile);
    rsx! {
        section { class: "card",
            h3 { "Automatic sync targets" }
            div { class: "line",
                div { strong { "System time zone" } small { "Current · {s.settings.zone}" } }
                Switch {
                    checked: a.zone,
                    disabled: s.busy,
                    aria_label: "Auto-sync time zone",
                    onchange: move |v| {
                        let mut next = a;
                        next.zone = v;
                        if !next.zone && !next.locale { next.locale = true; }
                        c.update_pref(next);
                    }
                }
            }
            div { class: "line",
                div { strong { "Region & locale" } small { "Current · {s.settings.locale}" } }
                Switch {
                    checked: a.locale,
                    disabled: s.busy,
                    aria_label: "Auto-sync region and locale",
                    onchange: move |v| {
                        let mut next = a;
                        next.locale = v;
                        if !next.zone && !next.locale { next.zone = true; }
                        c.update_pref(next);
                    }
                }
            }
            div { class: "line",
                div { strong { "Start private Firefox on sync" } small { "Launch an isolated Firefox profile with DoH and WebRTC off." } }
                Switch {
                    checked: a.firefox,
                    disabled: s.busy,
                    aria_label: "Start private Firefox on sync",
                    onchange: move |v| {
                        let mut next = a;
                        next.firefox = v;
                        if !v { next.share_city = false; }
                        c.update_pref(next);
                    }
                }
            }
        }
        {passwordless_card(c, s)}
        section { class: "card",
            div { class: "line",
                div { strong { "Original settings" } small { "Turning Meridian off automatically restores saved values. You can also inspect them here." } }
                Button { class: "secondary", disabled: s.busy, onclick: move |_| state.write().review_restore = true, "Review restore" }
            }
            div { class: "line",
                div { strong { "Keep running when closed" }
                    small { if !s.tray_available { "No tray host detected. Closing exits Meridian." }
                        else if cfg!(target_os = "macos") { "Use the menu bar icon to reopen or quit." }
                        else { "Use the system tray icon to reopen or quit." } }
                }
                Switch { checked: s.tray_available && s.tray_enabled, disabled: !s.tray_available, aria_label: "Keep running when closed", onchange: move |enabled| {
                    match meridian::preferences::save_tray(enabled) {
                        Ok(()) => state.write().tray_enabled = enabled,
                        Err(e) => state.write().message = Some(Err(e)),
                    }
                } }
            }
        }
        section { class: "card detail",
            div { class: "card-title", h3 { "Manual override" }
                if let Some(p) = exit {
                    Button { class: "plain link", onclick: move |_| {
                        let mut data = state.write();
                        data.manual = false;
                        data.selected = Some(p);
                    }, "Use IP location" Icon { name: "map-pin" } }
                }
            }
            select { aria_label: "Target time zone and region", value: "{current}",
                onchange: move |evt| {
                    let mut data = state.write();
                    data.selected = available_profiles().iter().copied().find(|p| p.zone.name() == evt.value());
                    data.manual = data.selected.is_some();
                },
                option { value: "", "Select a country and time zone" }
                for &p in choices {
                    option { value: "{p.zone}", selected: s.selected == Some(p), "{p.country} · {p.zone}" }
                }
            }
            div { class: "line", div { strong { "Apply time zone" } small { "Current · {s.settings.zone}" } }
                Switch { checked: s.zone, aria_label: "Change time zone", onchange: move |on| state.write().zone = on }
            }
            div { class: "line", div { strong { "Apply region & locale" } small { "Target · {locale}" } }
                Switch { checked: s.locale, aria_label: "Change region and locale", onchange: move |on| state.write().locale = on }
            }
            Button { disabled: s.busy || s.selected.is_none() || !(s.zone || s.locale),
                onclick: move |_| {
                    let mut data = state.write();
                    data.pending = data.selected.map(|profile| Changes { profile, zone: data.zone, locale: data.locale });
                },
                "Review changes" Icon { name: "arrow-right" }
            }
        }
        section { class: "card",
            h3 { "Location services" }
            {setting(c, Panel::Location, "map-pin", "Location permissions", location_status())}
            {simulation(c, s)}
        }
    }
}

#[cfg(target_os = "macos")]
fn passwordless_card(c: Controller, s: &State) -> Element {
    let status = if s.passwordless_tz {
        "Active · Toggling ON/OFF updates your time zone with no password prompt."
    } else {
        "One-time setup installs a scoped root helper for systemsetup only, eliminating repeated password prompts."
    };
    rsx! {
        section { class: "card",
            div { class: "card-title",
                h3 { "No password on toggle" }
                if s.passwordless_tz {
                    Badge { class: "mint", i {} "Enabled" }
                } else {
                    Badge { class: "neutral", "macOS helper" }
                }
            }
            div { class: "line",
                div {
                    strong { "Passwordless time zone switching" }
                    small { "{status}" }
                }
                Switch {
                    checked: s.passwordless_tz,
                    disabled: s.busy,
                    aria_label: "Passwordless time zone switching",
                    onchange: move |on| c.set_passwordless(on),
                }
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn passwordless_card(_: Controller, _: &State) -> Element {
    rsx! {}
}

#[cfg(target_os = "macos")]
fn simulation(c: Controller, s: &State) -> Element {
    rsx! {
        div { class: "line",
            div { strong { "Meridian location access" } small { "Optional. Request permission without reading your coordinates." } }
            Button { class: "secondary", disabled: s.busy, onclick: move |_| {
                let mut state = c.0;
                match crate::location::request() {
                    Ok(false) => c.open(Panel::Location),
                    Ok(true) => state.write().message = Some(Ok("Permission requested. Review Location Services in System Settings.".into())),
                    Err(e) => state.write().message = Some(Err(e)),
                }
            }, "Request or review" }
        }
        div { class: "line",
            div { strong { "Core Location simulation" } small { "Export the last checked VPN city as GPX for Xcode." } }
            Button { class: "secondary", disabled: s.busy || !s.tunnel() || s.exit.is_none(), onclick: move |_| c.export(), "Export GPX" }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn simulation(_: Controller, _: &State) -> Element {
    rsx! {}
}

fn available_profiles() -> &'static [meridian::Profile] {
    static ALL: std::sync::OnceLock<Vec<meridian::Profile>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut list: Vec<_> = profiles().collect();
        list.sort_by_key(|p| p.country);
        list
    })
}

fn browser(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    let available = s.tunnel() && s.exit.is_some();
    rsx! {
        section { class: "card detail",
            div { class: "card-title", h3 { "Private Firefox session" } Badge { class: "purple", "New profile" } }
            p { "Launch Firefox with a temporary profile. Existing profiles, other browsers and system DNS stay unchanged." }
            div { class: "line", div { strong { "DNS over HTTPS" } small { "Send DNS queries to Cloudflare in Firefox’s strict mode." } } Icon { name: "lock-keyhole" } }
            div { class: "line", div { strong { "WebRTC disabled" } small { "Voice and video calls that need WebRTC won’t work." } } Icon { name: "shield" } }
            div { class: "line", div { strong { "Offer VPN city to websites" }
                if available { small { "Recheck via ipwho.is at launch. Sites still need permission." } }
                else { small { "Location blocked. Check a tunnel IP to enable this option." } }
            }
                Switch { checked: s.share_city, disabled: s.busy || !available, aria_label: "Offer VPN city", onchange: move |on| state.write().share_city = on }
            }
            Button { disabled: s.busy, onclick: move |_| c.firefox(), Icon { name: "arrow-up-right" } "Launch Firefox" }
        }
        section { class: "card detail",
            h3 { "Session limits" }
            p { "Firefox must be installed. DNS exceptions and browser policies can override preferences. This does not block traffic if the VPN disconnects." }
            p { "Close Firefox before Meridian to allow profile cleanup. Start a new session after changing VPN locations." }
        }
    }
}
