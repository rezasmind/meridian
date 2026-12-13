// Rust/UI button, badge and switch, adapted from rust-ui/ui 9fc5802.
// Local CSS replaces tw_merge. The parent owns each switch's state.
// Copyright (c) 2026 Max Wells. See LICENSE-RustUI.
use dioxus::prelude::*;

#[component]
pub fn Button(
    #[props(default)] class: &'static str,
    #[props(optional)] disabled: bool,
    #[props(into, optional)] aria_label: Option<String>,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        button {
            r#type: "button", class: "btn {class}", disabled,
            "aria-label": aria_label.as_deref(), title: aria_label.as_deref(),
            onclick: move |event| onclick.call(event),
            {children}
        }
    }
}

#[component]
pub fn Badge(#[props(default)] class: &'static str, children: Element) -> Element {
    rsx! { span { class: "badge {class}", {children} } }
}

#[component]
pub fn Switch(
    checked: bool,
    aria_label: &'static str,
    #[props(optional)] disabled: bool,
    onchange: EventHandler<bool>,
) -> Element {
    let state = if checked { "checked" } else { "unchecked" };
    rsx! {
        button {
            "data-name": "Switch", "data-state": state, class: "switch",
            r#type: "button", role: "switch", aria_checked: "{checked}",
            aria_label, disabled, onclick: move |_| onchange.call(!checked),
            span { "data-state": state }
        }
    }
}

#[component]
pub fn Icon(name: &'static str) -> Element {
    rsx! { svg {
        class: "icon", "aria-hidden": "true", view_box: "0 0 24 24",
        fill: "none", stroke: "currentColor", stroke_width: "1.8",
        stroke_linecap: "round", stroke_linejoin: "round",
        dangerous_inner_html: format!(r##"<use href="#{name}"/>"##)
    } }
}
