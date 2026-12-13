use crate::{components::*, state::*};
use dioxus::prelude::*;
use meridian::{
    preferences::Mode,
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

pub fn app() -> Element {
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
    let heading = PAGES[s.page as usize].1;
    let watching = if s.waiting_for_vpn() {
        "Waiting for VPN"
    } else if s.automation.is_some() {
        "Automatic"
    } else {
        "Manual mode"
    };
    let mode_icon = if s.automation.is_some() {
        "radio"
    } else {
        "compass"
    };
    let progress = if s.syncing {
        "Applying settings • Check for a system permission prompt"
    } else {
        "Checking your connection…"
    };
    rsx! {
        style { {include_str!("../assets/style.css")} }
        div { dangerous_inner_html: include_str!("../assets/icons.svg") }
        if cfg!(target_os = "macos") {
            div {
                class:"window-grip", aria_hidden:"true",
                onmousedown: move |event| {
                    if event.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary) {
                        dioxus::desktop::window().drag();
                    }
                },
            }
        }
        if s.busy && s.settings.zone.is_empty() {
            div { class:"loading", role:"status", Icon { name:"compass" } "Reading device settings…" }
        } else if s.setup || s.configuring {
            {onboarding(c, &s, progress)}
        } else {
        div { class: "shell",
            aside {
                div { class: "brand",
                    svg { view_box: "0 0 40 40", fill: "none", "aria-hidden": "true",
                        circle { cx:"20", cy:"20", r:"15", stroke:"#aa91ff", stroke_width:"3" }
                        ellipse { cx:"20", cy:"20", rx:"7", ry:"15", transform:"rotate(33 20 20)", stroke:"#c8b8ff", stroke_width:"2.6" }
                        path { d:"M2 28 Q18 27 38 11", stroke:"#946aff", stroke_width:"3", stroke_linecap:"round" }
                    }
                    "Meridian"
                }
                nav {
                    for (page, label, icon) in PAGES {
                        button { class: if page == s.page { "nav active" } else { "nav" },
                            onclick: move |_| state.write().visit(page),
                            Icon { name: icon } "{label}"
                            if page == Page::Updates && s.update.is_some() {
                                span { class:"update-dot", aria_label:"Update available", "●" }
                            }
                        }
                    }
                }
                div { class:"device",
                    Icon { name:"monitor" }
                    div { strong { "{OS}" } small { "This device" } }
                }
            }
            main {
                header {
                    h1 { "{heading}" }
                    div { class:"tools",
                        span { class:"mode", Icon { name: mode_icon } "{watching}" }
                        Button { class:"square", disabled:s.busy, aria_label:"Refresh local settings", onclick:move |_| c.refresh(), Icon { name:"refresh-cw" } }
                    }
                }
                if let Some(message) = s.message.as_ref() {
                    div { class: if message.is_ok() { "notice" } else { "notice error" }, role:"status",
                        Icon { name:"info" }
                        span { {match message { Ok(t) | Err(t) => t.clone() }} }
                        Button { class:"plain", aria_label:"Dismiss", onclick:move |_| state.write().message=None, Icon { name:"x" } }
                    }
                }
                if s.busy { div { class:"progress", role:"status", "{progress}" } }
                match s.page {
                    Page::Overview => overview(c, &s),
                    Page::Network => network(c, &s),
                    Page::System => system(c, &s),
                    Page::Browser => browser(c, &s),
                    Page::Updates => updates(c, &s),
                }
            }
        }
        }
    }
}

fn onboarding(c: Controller, s: &State, progress: &'static str) -> Element {
    let mut state = c.0;
    let a = s.draft;
    let explanation = if cfg!(target_os = "linux") {
        "Linux may ask for authentication. Changes affect system defaults for all users."
    } else if cfg!(windows) {
        "Windows may ask for administrator approval to change the time zone."
    } else {
        "To prevent resets, turn off automatic time zone in macOS Date & Time. Changes may require administrator approval."
    };
    rsx! {
        div { class:"welcome",
            section { class:"intro",
                div { class:"brand", Icon { name:"compass" } "Meridian" }
                div { class:"intro-copy",
                    h1 { "Follow your IP" }
                    p { "Keep your device in sync with your network location, even when you switch VPN servers." }
                }
                div { class:"earth", aria_hidden:"true", dangerous_inner_html: include_str!("../assets/globe.svg") }
            }
            main { class:"setup",
                section {
                    h1 { "Automatic setup" }
                    p { "Meridian checks your public IP on launch and every 3 minutes using ipwho.is and Cloudflare DNS." }
                    if let Some(Err(e)) = &s.message { div { class:"notice error", role:"alert", "{e}" } }
                    div { class:"line",
                        Icon { name:"clock-3" }
                        div { strong { "Time zone" } small { "Match local time and daylight saving." } }
                        Switch { checked:a.zone, disabled:s.busy, aria_label:"Automatic time zone", onchange:move |v| state.write().draft.zone=v }
                    }
                    div { class:"line",
                        Icon { name:"languages" }
                        div { strong { "Region & locale" } small { "Update language and regional formats." } }
                        Switch { checked:a.locale, disabled:s.busy, aria_label:"Automatic region and locale", onchange:move |v| state.write().draft.locale=v }
                    }
                    div { class:"line",
                        Icon { name:"network" }
                        div { strong { "VPN only" }
                            small { if a.vpn_only { "Wait for a tunnel before checking your IP." } else { "Check direct connections and VPNs." } }
                        }
                        Switch { checked:a.vpn_only, disabled:s.busy, aria_label:"VPN only", onchange:move |v| state.write().draft.vpn_only=v }
                    }
                    div { class:"line",
                        Icon { name:"shield-check" }
                        div { strong { "Start private Firefox" } small { "Open a fresh profile with encrypted DNS and WebRTC off." } }
                        Switch { checked:a.firefox, disabled:s.busy, aria_label:"Start private Firefox", onchange:move |v| {
                            let mut data = state.write();
                            data.draft.firefox = v;
                            if !v { data.draft.share_city = false; }
                        } }
                    }
                    if a.firefox {
                        div { class:"line",
                            Icon { name:"map-pin" }
                            div { strong { "Use VPN city in Firefox" } small { "Sites still ask permission. Device GPS stays unchanged." } }
                            Switch { checked:a.share_city, disabled:s.busy, aria_label:"Use VPN city in Firefox", onchange:move |v| state.write().draft.share_city=v }
                        }
                    }
                    div { class:"consent",
                        Icon { name:"lock-keyhole" }
                        small { "{explanation} Changes persist after you quit. You can turn automation off at any time." }
                    }
                    if s.busy {
                        div { class:"progress", role:"status", "{progress}" }
                    } else {
                        div { class:"actions",
                            Button { disabled:!a.zone && !a.locale, onclick:move |_| c.choose(Mode::Automatic(a)),
                                "Allow & start" Icon { name:"arrow-right" }
                            }
                            Button { class:"plain", onclick:move |_| c.choose(Mode::Manual), "Use manual mode" }
                            if s.automation.is_some() {
                                Button { class:"plain", onclick:move |_| state.write().setup=false, "Cancel" }
                            }
                        }
                        if !a.zone && !a.locale { small { "Choose time zone or region to start." } }
                    }
                }
            }
        }
    }
}

fn hero(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    let status = if s.tunnel() {
        "Tunnel detected"
    } else if s.route.is_some() {
        "Direct route"
    } else {
        "Route unknown"
    };
    let iface = s.route.as_ref().map_or("Unavailable", |r| &r.interface);
    let title = if let Some(e) = &s.exit {
        if e.city.is_empty() {
            e.profile.country.to_string()
        } else {
            format!("{}, {}", e.city, e.profile.country)
        }
    } else {
        "Network location".to_owned()
    };
    let reveal = if s.show_ip {
        "Hide IP address"
    } else {
        "Show IP address"
    };
    let eye_icon = if s.show_ip { "eye-off" } else { "eye" };
    let badge = if s.tunnel() { "mint" } else { "neutral" };
    rsx! {
        section { class: "hero",
            div { class:"art", aria_hidden:"true", dangerous_inner_html:include_str!("../assets/globe.svg") }
            div { class:"hero-copy",
                div { class:"status",
                    Badge { class: badge, i {} "{status}" }
                    span { class:"mono", "{iface}" }
                }
                h2 { title:"{title}", "{title}" }
                if let Some(exit) = &s.exit {
                    div { class:"address",
                        if s.show_ip { "{exit.ip}" } else { "•••.•••.•••.•••" }
                        Button { class:"plain", aria_label:reveal, onclick:move |_| state.write().show_ip = !state().show_ip,
                            Icon { name: eye_icon }
                        }
                    }
                } else {
                    p { "Find your public IP and match your device to its location." }
                }
                div { class:"actions",
                    if s.exit.is_some() {
                        Button { disabled:s.busy, onclick:move |_| state.write().visit(Page::System), "Review settings" Icon { name:"arrow-right" } }
                        Button { class:"secondary", disabled:s.busy, onclick:move |_| c.check(), Icon { name:"refresh-cw" } "Check again" }
                    } else {
                        Button { disabled:s.busy, onclick:move |_| c.check(), Icon { name:"scan-line" } "Check public IP" }
                        small { "via ipwho.is" }
                    }
                }
            }
        }
    }
}

fn direct_ip(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    rsx! {
        if !s.tunnel() && s.route.is_some() {
            section { class:"card",
                div { class:"line",
                    div {
                        strong { "Direct IP · Iran" }
                        small { "One check shares your IP with api.ipmyp.ir using system DNS. No settings change." }
                        if let Some(ip) = s.iran_ip {
                            Button { class:"plain link", onclick:move |_| state.write().show_iran = !state().show_iran,
                                if s.show_iran { "{ip} · Hide" } else { "Reveal IP" }
                            }
                        }
                    }
                    Button { class:"secondary", disabled:s.busy, onclick:move |_| c.check_iran(), "Check via IPMYP" }
                }
            }
        }
    }
}

fn overview(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    rsx! {
        {hero(c,s)}
        {direct_ip(c,s)}
        div { class:"grid",
            section { class:"card",
                div { class:"card-title", h3 { "System settings" }
                    Button { class:"plain link", onclick:move |_| state.write().visit(Page::System), "Manage" Icon { name:"chevron-right" } }
                }
                {setting(c, Panel::Clock, "clock-3", "Time zone", &s.settings.zone)}
                {setting(c, Panel::Region, "languages", "Region & locale", &s.settings.locale)}
                {setting(c, Panel::Location, "map-pin", "Location permissions", location_status())}
            }
            section { class:"card",
                div { class:"card-title", h3 { "Next session" } Badge { class:"purple", "Firefox" } }
                div { class:"features",
                    {feature("lock-keyhole","Encrypted DNS","HTTPS only")}
                    {feature("shield","WebRTC","Disabled")}
                    {feature("locate-fixed","Firefox location",if s.share_city { "VPN city" } else { "Blocked" })}
                }
                Button { class:"secondary wide", onclick:move |_| state.write().visit(Page::Browser),
                    "Set up private session" Icon { name:"arrow-right" }
                }
            }
        }
        {watch(c,s)}
    }
}

fn location_status() -> &'static str {
    #[cfg(target_os = "macos")]
    return crate::location::status();
    #[cfg(not(target_os = "macos"))]
    "Review in system settings"
}

fn feature(icon: &'static str, title: &str, value: &str) -> Element {
    rsx! { div { class:"feature", Icon { name:icon } "{title}" span { "{value}" } } }
}

fn setting(c: Controller, panel: Panel, icon: &'static str, name: &str, value: &str) -> Element {
    rsx! {
        button { class:"setting", onclick:move |_| c.open(panel),
            span { class:"tile", Icon { name:icon } }
            span { strong { "{name}" } small { "{value}" } }
            Icon { name:"arrow-up-right" }
        }
    }
}

fn watch(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    let detail = match s.automation {
        None => "Set up automatic IP checks and system changes.",
        Some(a) if a.vpn_only => "Follow VPN connections only. Direct connections are skipped.",
        Some(_) => "Follow the public IP at launch and every 3 minutes.",
    };
    rsx! {
        section { class:"card watch",
            span { class:"tile", Icon { name:"radar" } }
            div { strong { "Automatic changes" }
                small { "{detail}" }
            }
            Button { class:"plain link edit", disabled:s.busy, onclick:move |_| state.write().edit_setup(), "Configure" }
            Switch { checked:s.automation.is_some(), disabled:s.busy, aria_label:"Automatic changes", onchange:move |on| {
                if on { state.write().edit_setup(); } else { c.choose(Mode::Manual); }
            } }
        }
    }
}

fn network(c: Controller, s: &State) -> Element {
    rsx! {
        {hero(c,s)}
        {direct_ip(c,s)}
        {watch(c,s)}
        section { class:"card",
            h3 { "Network controls" }
            {setting(c,Panel::Vpn,"network","VPN connections","Connect or disconnect with your VPN provider")}
            {setting(c,Panel::Network,"wifi","Network & DNS","Review adapters, DNS servers and routes")}
            p { class:"fine", "Tunnel detection uses the IPv4 route to 1.1.1.1. Other apps and IPv6 may use another route. Lookups use Cloudflare DNS over HTTPS and share your public IP with ipwho.is." }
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
        section { class:"card detail",
            div { class:"card-title",
                h3 { "Meridian v{current}" }
                Badge { class:"neutral", "{OS}" }
            }
            div { class:"line",
                div { role:"status",
                    strong { "Stable releases" }
                    small {
                        if s.checking_updates { "Checking GitHub…" }
                        else if waiting { "Waiting for a VPN tunnel." }
                        else if let Some(result) = &s.update_status {
                            {match result { Ok(text) | Err(text) => text.clone() }}
                        } else { "Check GitHub for a newer version." }
                    }
                }
                Button { class:"secondary", disabled:s.checking_updates || waiting,
                    onclick:move |_| c.check_updates(), "Check now"
                }
            }
            if let Some(update) = &s.update {
                div { class:"line",
                    div {
                        strong { "{update.tag()}" }
                        if let Some(file) = update.package() { small { "{file}" } }
                        else { small { "No matching package. Review the available builds on GitHub." } }
                    }
                    if update.package().is_some() {
                        Button { disabled:s.busy || waiting, onclick:move |_| c.open_update(true), "Download" }
                    }
                }
                Button { class:"plain link", disabled:s.busy || waiting, onclick:move |_| c.open_update(false),
                    "Release notes & checksums" Icon { name:"arrow-up-right" }
                }
                p { class:"fine", "Verify the checksum, quit Meridian, then replace the app with the extracted build." }
            }
        }
        section { class:"card",
            div { class:"line",
                div { strong { "Automatic update checks" }
                    small { "Check at launch and every 24 hours while Meridian is open." }
                }
                Switch { checked:s.auto_updates, aria_label:"Automatic update checks",
                    onchange:move |enabled| c.enable_updates(enabled)
                }
            }
            p { class:"fine", "Checks contact GitHub and Cloudflare DNS. VPN-only mode applies while enabled. Downloads open in your browser and installation is manual." }
        }
    }
}

fn system(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    if let Some(change) = s.pending {
        let changes = summary(change);
        return rsx! {
            section { class:"card detail",
                h3 { "Confirm system changes" }
                p { "Current settings are {s.settings.zone} and {s.settings.locale}." }
                if !s.manual { p { "Meridian will recheck this IP location via ipwho.is before applying." } }
                div { class:"line", strong { "{change.profile.country}" } span { "{changes}" } }
                p { "These settings persist after Meridian closes. Automatic time zone settings may override changes. The OS may ask for authorization." }
                if change.locale { p { "This may change language and number or date formats. Linux applies the system default for all users." } }
                if s.automation.is_some() { p { "Automatic settings will apply again when the IP changes or Meridian restarts." } }
                div { class:"actions",
                    Button { onclick:move |_| c.apply(change,false), "Apply changes" }
                    Button { class:"secondary", onclick:move |_| state.write().pending=None, "Cancel" }
                }
            }
        };
    }
    if s.review_restore {
        return rsx! {
            section { class:"card detail",
                h3 { "Restore original settings" }
                if let Some(original) = &s.original {
                    p { "This turns off automatic changes and restores the values saved before Meridian changed them." }
                    if let Some(zone) = &original.zone { div { class:"line", strong { "Time zone" } span { "{zone}" } } }
                    if let Some(locale) = &original.locale { div { class:"line", strong { "Locale" } span { "{locale}" } } }
                    if let Some(region) = original.region { div { class:"line", strong { "Home region ID" } span { "{region}" } } }
                    Button { disabled:s.busy, onclick:move |_| c.restore(), "Restore and turn off" }
                } else {
                    p { "No saved settings yet. Meridian saves each value before changing it, starting in version 0.2.6." }
                }
                Button { class:"secondary", disabled:s.busy, onclick:move |_| state.write().review_restore=false, "Back" }
            }
        };
    }
    let choices = available_profiles();
    let current = s.selected.map_or(String::new(), |p| p.zone.to_string());
    let locale = s.selected.map_or("Choose a location first", |p| p.locale);
    let exit = s.exit.as_ref().map(|e| e.profile);
    rsx! {
        section { class:"card detail",
            div { class:"card-title", h3 { "Target location" }
                if let Some(p) = exit {
                    Button { class:"plain link", onclick:move |_| {
                        let mut data = state.write();
                        data.manual = false;
                        data.selected = Some(p);
                    }, "Use IP location" Icon { name:"map-pin" } }
                }
            }
            select { aria_label:"Target time zone and region", value:"{current}",
                onchange:move |evt| {
                    let mut data = state.write();
                    data.selected=available_profiles().iter().copied().find(|p| p.zone.name()==evt.value());
                    data.manual=data.selected.is_some();
                },
                option { value:"", "Select a country and time zone" }
                for &p in choices {
                    option { value:"{p.zone}", selected:s.selected==Some(p), "{p.country} · {p.zone}" }
                }
            }
            div { class:"line", div { strong { "System time zone" } small { "Current · {s.settings.zone}" } }
                Switch { checked:s.zone, aria_label:"Change time zone", onchange:move |on| state.write().zone=on }
            }
            div { class:"line", div { strong { "Region & locale" } small { "Current · {s.settings.locale}     /     Target · {locale}" } }
                Switch { checked:s.locale, aria_label:"Change region and locale", onchange:move |on| state.write().locale=on }
            }
            Button { disabled:s.busy || s.selected.is_none() || !(s.zone || s.locale),
                onclick:move |_| {
                    let mut data = state.write();
                    data.pending = data.selected.map(|profile| Changes { profile, zone:data.zone, locale:data.locale });
                },
                "Review changes" Icon { name:"arrow-right" }
            }
        }
        section { class:"card",
            div { class:"line",
                div { strong { "Original settings" } small { "Restore the time zone and formats saved before changes." } }
                Button { class:"secondary", disabled:s.busy, onclick:move |_| state.write().review_restore=true, "Review restore" }
            }
            div { class:"line",
                div { strong { "Keep running when closed" }
                    small { if !s.tray_available { "No tray host detected. Closing exits Meridian." }
                        else if cfg!(target_os="macos") { "Use the menu bar icon to reopen or quit." }
                        else { "Use the system tray icon to reopen or quit." } }
                }
                Switch { checked:s.tray_available && s.tray_enabled, disabled:!s.tray_available, aria_label:"Keep running when closed", onchange:move |enabled| {
                    match meridian::preferences::save_tray(enabled) {
                        Ok(()) => state.write().tray_enabled=enabled,
                        Err(e) => state.write().message=Some(Err(e)),
                    }
                } }
            }
        }
        section { class:"card",
            h3 { "Location services" }
            {setting(c,Panel::Location,"map-pin","Location permissions",location_status())}
            p { class:"fine", "System location stays under OS control. To use an approximate VPN location for websites, open Browser privacy." }
            {simulation(c, s)}
        }
    }
}

#[cfg(target_os = "macos")]
fn simulation(c: Controller, s: &State) -> Element {
    rsx! {
        div { class:"line",
            div { strong { "Meridian location access" } small { "Optional. Request permission without reading your coordinates." } }
            Button { class:"secondary", disabled:s.busy, onclick:move |_| {
                let mut state = c.0;
                match crate::location::request() {
                    Ok(false) => c.open(Panel::Location),
                    Ok(true) => state.write().message = Some(Ok("Permission requested. Review Location Services in System Settings.".into())),
                    Err(e) => state.write().message = Some(Err(e)),
                }
            }, "Request or review" }
        }
        div { class:"line",
            div { strong { "Core Location simulation" } small { "Use the last checked VPN city in the Xcode debugger." } }
            Button { class:"secondary", disabled:s.busy || !s.tunnel() || s.exit.is_none(), onclick:move |_| c.export(), "Export GPX" }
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
        section { class:"card detail",
            div { class:"card-title", h3 { "Private Firefox session" } Badge { class:"purple", "New profile" } }
            p { "Launch Firefox with a temporary profile. Existing profiles, other browsers and system DNS stay unchanged." }
            div { class:"line", div { strong { "DNS over HTTPS" } small { "Send DNS queries to Cloudflare in Firefox’s strict mode." } } Icon { name:"lock-keyhole" } }
            div { class:"line", div { strong { "WebRTC disabled" } small { "Voice and video calls that need WebRTC won’t work." } } Icon { name:"shield" } }
            div { class:"line", div { strong { "Offer VPN city to websites" }
                if available { small { "Recheck via ipwho.is at launch. Sites still need permission." } }
                else { small { "Location blocked. Check a tunnel IP to enable this option." } }
            }
                Switch { checked:s.share_city, disabled:s.busy || !available, aria_label:"Offer VPN city", onchange:move |on| state.write().share_city=on }
            }
            Button { disabled:s.busy, onclick:move |_| c.firefox(), Icon { name:"arrow-up-right" } "Launch Firefox" }
        }
        section { class:"card detail",
            h3 { "Session limits" }
            p { "Firefox must be installed. DNS exceptions and browser policies can override preferences. This does not block traffic if the VPN disconnects." }
            p { "Close Firefox before Meridian to allow profile cleanup. Start a new session after changing VPN locations." }
        }
    }
}
