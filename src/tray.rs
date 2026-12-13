use crate::state::{Controller, Page};
use dioxus::desktop::{
    WindowCloseBehaviour,
    trayicon::{
        Icon, TrayIcon, TrayIconBuilder,
        menu::{Menu, MenuItem},
    },
    use_tray_menu_event_handler, use_window,
};
use dioxus::prelude::*;
use meridian::preferences;

fn create() -> Option<TrayIcon> {
    #[cfg(target_os = "linux")]
    {
        let host = std::process::Command::new("/usr/bin/gdbus")
            .args([
                "call",
                "--session",
                "--timeout",
                "2",
                "--dest",
                "org.kde.StatusNotifierWatcher",
                "--object-path",
                "/StatusNotifierWatcher",
                "--method",
                "org.freedesktop.DBus.Properties.Get",
                "org.kde.StatusNotifierWatcher",
                "IsStatusNotifierHostRegistered",
            ])
            .output()
            .ok()?;
        if !host.status.success() || !String::from_utf8_lossy(&host.stdout).contains("true") {
            return None;
        }
    }

    let menu = Menu::new();
    for (id, label) in [
        ("open", "Open Meridian"),
        ("settings", "System settings"),
        ("restore", "Restore original settings…"),
        ("quit", "Quit Meridian"),
    ] {
        menu.append(&MenuItem::with_id(id, label, true, None))
            .ok()?;
    }
    let mut pixels = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32 {
        for x in 0..32 {
            let (x, y) = (x as f32 - 15.5, y as f32 - 15.5);
            let ring = (x.hypot(y) - 12.).abs() < 1.5;
            let meridian = ((x * 0.87 + y * 0.5) * 2.).hypot(y * 0.87 - x * 0.5);
            let orbit = (y + x * 0.4).abs() < 1.6;
            let alpha = if ring || (meridian - 12.).abs() < 1.7 || orbit {
                255
            } else {
                0
            };
            let rgb = if orbit {
                [105, 240, 207]
            } else {
                [177, 147, 255]
            };
            pixels.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        }
    }
    TrayIconBuilder::new()
        .with_tooltip("Meridian")
        .with_icon(Icon::from_rgba(pixels, 32, 32).ok()?)
        .with_icon_as_template(cfg!(target_os = "macos"))
        .with_menu(Box::new(menu))
        .build()
        .ok()
}

pub fn use_tray(mut c: Controller) {
    let tray = use_hook(create);
    let window = use_window();
    let available = tray.is_some();
    use_hook(move || {
        let mut state = c.0.write();
        state.tray_available = available;
        state.tray_enabled = preferences::close_to_tray();
    });
    let enabled = available && c.0.read().tray_enabled;
    window.set_close_behavior(if enabled {
        WindowCloseBehaviour::WindowHides
    } else {
        WindowCloseBehaviour::WindowCloses
    });
    // Dioxus registers the shared muda receiver before the tray receiver.
    let handle = move |event: &dioxus::desktop::muda::MenuEvent| {
        let id = event.id.0.as_str();
        if !matches!(id, "quit" | "open" | "settings" | "restore") {
            return;
        }
        if id == "quit" && !c.0.peek().syncing {
            window.set_close_behavior(WindowCloseBehaviour::WindowCloses);
            window.close();
            return;
        }
        window.set_visible(true);
        window.set_minimized(false);
        window.set_focus();
        let mut state = c.0.write();
        if state.busy || state.setup || state.pending.is_some() {
            return;
        }
        match id {
            "settings" => state.visit(Page::System),
            "restore" => {
                state.visit(Page::System);
                state.review_restore = true;
            }
            _ => {}
        }
    };
    dioxus::desktop::use_muda_event_handler(handle.clone());
    use_tray_menu_event_handler(handle);
}
