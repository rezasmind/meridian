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

pub fn app() -> Element {
    let mut state = use_signal(State::initial);
    let c = Controller(state);
    use_hook(move || c.init());
    let s = state();
    let heading = PAGES[s.page as usize].1;
    let watching = if s.monitoring {
        "Monitoring"
    } else {
        "Manual mode"
    };
    let mode_icon = if s.monitoring { "radio" } else { "compass" };
    rsx! {
        style { {include_str!("../assets/style.css")} }
        div { dangerous_inner_html: include_str!("../assets/icons.svg") }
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
                if s.busy { div { class:"progress", role:"status", "Working…" } }
                match s.page {
                    Page::Overview => overview(c, &s),
                    Page::Network => network(c, &s),
                    Page::System => system(c, &s),
                    Page::Browser => browser(c, &s),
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
                        Button { class:"secondary", disabled:s.busy, onclick:move |_| c.check(false), Icon { name:"refresh-cw" } "Check again" }
                    } else {
                        Button { disabled:s.busy || s.route.is_none(), onclick:move |_| c.check(false), Icon { name:"scan-line" } "Check public IP" }
                        small { "via ipwho.is" }
                    }
                }
            }
        }
    }
}

fn overview(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    rsx! {
        {hero(c,s)}
        div { class:"grid",
            section { class:"card",
                div { class:"card-title", h3 { "System settings" }
                    Button { class:"plain link", onclick:move |_| state.write().visit(Page::System), "Manage" Icon { name:"chevron-right" } }
                }
                {setting(c, Panel::Clock, "clock-3", "Time zone", &s.settings.zone)}
                {setting(c, Panel::Region, "languages", "Region & locale", &s.settings.locale)}
                {setting(c, Panel::Location, "map-pin", "Location permissions", "Review in system settings")}
            }
            section { class:"card",
                div { class:"card-title", h3 { "Next session" } Badge { class:"purple", "Firefox" } }
                div { class:"features",
                    {feature("lock-keyhole","Encrypted DNS","HTTPS only")}
                    {feature("shield","WebRTC","Disabled")}
                    {feature("locate-fixed","Location",if s.share_city { "VPN city" } else { "Blocked" })}
                }
                Button { class:"secondary wide", onclick:move |_| state.write().visit(Page::Browser),
                    "Set up private session" Icon { name:"arrow-right" }
                }
            }
        }
        {watch(c,s)}
    }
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
    rsx! {
        section { class:"card watch",
            span { class:"tile", Icon { name:"radar" } }
            div { strong { "Monitor VPN changes" }
                small { "Check the tunnel IP via ipwho.is every 3 minutes while Meridian is open." }
            }
            Switch { checked:s.monitoring, disabled:s.busy, aria_label:"Monitor VPN changes", onchange:move |on| c.monitor(on) }
        }
    }
}

fn network(c: Controller, s: &State) -> Element {
    let mut state = c.0;
    rsx! {
        {hero(c,s)}
        {watch(c,s)}
        section { class:"card",
            h3 { "Network controls" }
            {setting(c,Panel::Vpn,"network","VPN connections","Connect or disconnect with your VPN provider")}
            {setting(c,Panel::Network,"wifi","Network & DNS","Review adapters, DNS servers and routes")}
            p { class:"fine", "Tunnel detection uses the IPv4 route to 1.1.1.1. Other apps and IPv6 may use another route. Lookups use Cloudflare DNS over HTTPS and share your public IP with ipwho.is." }
        }
        if s.monitoring {
            section { class:"card", h3 { "Approved settings" }
                if s.rules.is_empty() { p { "No automatic changes approved. Add a rule in System settings." } }
                for rule in s.rules.iter().copied() {
                    div { class:"line",
                        span { "{rule.profile.country} · {rule.profile.zone} — {summary(rule)}" }
                        Button { class:"secondary", disabled:s.busy, onclick:move |_| state.write().rules.retain(|r| *r!=rule), "Revoke" }
                    }
                }
                small { "Turning off monitoring clears approvals. Applied settings stay in effect." }
            }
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
                if s.remember && s.monitoring { p { "Reapply these settings when a tunnel IP returns to this country and time zone during this session." } }
                div { class:"actions",
                    Button { onclick:move |_| c.apply(change,false), "Apply changes" }
                    Button { class:"secondary", onclick:move |_| state.write().pending=None, "Cancel" }
                }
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
            if s.monitoring {
                div { class:"line", div { strong { "Apply again on VPN match" } small { "Only this country and time zone, until monitoring stops." } }
                    Switch { checked:s.remember, aria_label:"Apply again on VPN match", onchange:move |on| state.write().remember=on }
                }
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
            h3 { "Location services" }
            {setting(c,Panel::Location,"map-pin","Location permissions","Control which apps can use this device’s location")}
            p { class:"fine", "System location stays under OS control. To use an approximate VPN location for websites, open Browser privacy." }
            {simulation(c, s)}
        }
    }
}

#[cfg(target_os = "macos")]
fn simulation(c: Controller, s: &State) -> Element {
    rsx! {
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
