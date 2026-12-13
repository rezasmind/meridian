use crate::{Result, network::Exit};
use std::{fs::OpenOptions, io::Write, path::Path, process::Command};

// Each launch uses a new profile. Preferences never touch an existing browser profile.
pub fn preferences(location: Option<&Exit>) -> Result<String> {
    let mut prefs = String::from(
        r#"user_pref("media.peerconnection.enabled", false);
user_pref("network.trr.mode", 3);
user_pref("network.trr.uri", "https://mozilla.cloudflare-dns.com/dns-query");
user_pref("network.trr.bootstrapAddress", "1.1.1.1");
user_pref("network.trr.excluded-domains", "");
user_pref("network.dns.disablePrefetch", true);
user_pref("network.prefetch-next", false);
user_pref("network.captive-portal-service.enabled", false);
user_pref("network.connectivity-service.enabled", false);
user_pref("browser.privatebrowsing.autostart", true);
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("browser.aboutwelcome.enabled", false);
user_pref("browser.startup.homepage", "about:blank");
user_pref("browser.newtabpage.enabled", false);
user_pref("geo.provider.use_corelocation", false);
user_pref("geo.provider.ms-windows-location", false);
user_pref("geo.provider.use_winrt", false);
user_pref("geo.provider.use_geoclue", false);
user_pref("geo.wifi.scan", false);
"#,
    );
    if let Some(exit) = location {
        if !exit.route.tunnel || crate::network::route().as_ref() != Some(&exit.route) {
            return Err("Check the VPN exit again before sharing its location.".into());
        }
        let data = format!(
            r#"data:application/json,{{"location":{{"lat":{},"lng":{}}},"accuracy":25000}}"#,
            exit.latitude, exit.longitude
        );
        prefs.push_str(&format!(
            "user_pref(\"geo.provider.network.url\", {});\n",
            serde_json::json!(data)
        ));
        prefs.push_str("user_pref(\"permissions.default.geo\", 0);\n");
    } else {
        prefs.push_str(
            "user_pref(\"geo.enabled\", false);\nuser_pref(\"permissions.default.geo\", 2);\n",
        );
    }
    Ok(prefs)
}

pub fn launch(location: Option<&Exit>) -> Result<String> {
    #[cfg(target_os = "macos")]
    let paths = ["/Applications/Firefox.app/Contents/MacOS/firefox"];
    #[cfg(target_os = "linux")]
    let paths = [
        "/usr/bin/firefox",
        "/usr/bin/firefox-esr",
        "/snap/bin/firefox",
    ];
    #[cfg(windows)]
    let paths = [
        r"C:\Program Files\Mozilla Firefox\firefox.exe",
        r"C:\Program Files (x86)\Mozilla Firefox\firefox.exe",
    ];
    let firefox = paths
        .iter()
        .find(|p| Path::new(p).is_file())
        .ok_or("Install desktop Firefox in its standard location first.")?;
    let prefs = preferences(location)?;
    #[cfg(target_os = "linux")]
    let parent = std::env::home_dir().ok_or("Home directory unavailable.")?;
    #[cfg(not(target_os = "linux"))]
    let parent = std::env::temp_dir();
    let profile = tempfile::Builder::new()
        .prefix("meridian-")
        .tempdir_in(parent)
        .map_err(|_| "Cannot create a private profile.")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(profile.path(), std::fs::Permissions::from_mode(0o700))
            .map_err(|_| "Cannot secure the profile directory.")?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(profile.path().join("user.js"))
        .and_then(|mut f| f.write_all(prefs.as_bytes()))
        .map_err(|_| "Cannot write Firefox preferences.")?;
    let mut child = Command::new(firefox)
        .args(["-no-remote", "-profile"])
        .arg(profile.path())
        .args(["-private-window", "about:blank"])
        .spawn()
        .map_err(|_| "Firefox could not start.")?;
    std::thread::sleep(std::time::Duration::from_millis(950));
    if child
        .try_wait()
        .map_err(|_| "Firefox status unavailable.")?
        .is_some()
    {
        return Err("Firefox exited before the private session opened.".into());
    }
    std::thread::spawn(move || {
        let _ = child.wait();
        drop(profile);
    });
    Ok("Firefox started. Keep Meridian open until the private session ends.".into())
}
