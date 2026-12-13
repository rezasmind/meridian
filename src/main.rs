#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![deny(unsafe_code)]

#[cfg(target_os = "macos")]
mod location;

#[cfg(target_os = "macos")]
use dioxus::desktop::tao::platform::macos::WindowBuilderExtMacOS;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

mod components;
mod state;
mod tray;
mod ui;

fn main() {
    let window = WindowBuilder::new()
        .with_title("Meridian")
        .with_inner_size(LogicalSize::new(1140., 790.))
        .with_min_inner_size(LogicalSize::new(760., 610.));
    #[cfg(target_os = "macos")]
    let window = window
        .with_title_hidden(true)
        .with_titlebar_transparent(true)
        .with_fullsize_content_view(true);
    let config = Config::new()
        .with_window(window)
        .with_tray_icon_show_window_on_click(false)
        .with_background_color((13, 14, 18, 255))
        .with_disable_context_menu(true)
        .with_navigation_handler(|_| false)
        .with_custom_head(r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; connect-src 'self' dioxus: ipc: http://ipc.localhost ws://127.0.0.1:*; base-uri 'none'; form-action 'none'">"#.into());
    LaunchBuilder::desktop().with_cfg(config).launch(ui::app);
}
