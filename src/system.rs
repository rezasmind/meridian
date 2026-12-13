use crate::{Profile, Result, run};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    Network,
    Vpn,
    Location,
    Region,
    Clock,
}

#[cfg(target_os = "macos")]
pub fn export_gpx(exit: crate::network::Exit) -> Result<String> {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};
    if !exit.route.tunnel || crate::network::route().as_ref() != Some(&exit.route) {
        return Err("Check the tunnel IP before exporting.".into());
    }
    let path = run("/usr/bin/osascript", &["-e",
        r#"POSIX path of (choose file name with prompt "Save the last VPN city for Xcode simulation" default name "Meridian.gpx")"#])
        .map_err(|_| "Export canceled or unavailable.")?;
    if !path.ends_with(".gpx") {
        return Err("Choose a filename ending in .gpx.".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|_| "Choose a new filename in a writable folder.")?;
    writeln!(file, r#"<gpx version="1.1" creator="Meridian" xmlns="http://www.topografix.com/GPX/1/1"><wpt lat="{}" lon="{}"><name>VPN city</name></wpt></gpx>"#,
        exit.latitude, exit.longitude).map_err(|_| "Could not save GPX.")?;
    Ok("GPX saved. Import it into Xcode to simulate this location during debugging.".into())
}

pub fn open(panel: Panel) -> Result<()> {
    #[cfg(target_os = "macos")]
    run(
        "/usr/bin/open",
        &[match panel {
            Panel::Network => "x-apple.systempreferences:com.apple.Network-Settings.extension",
            Panel::Vpn => {
                "x-apple.systempreferences:com.apple.NetworkExtensionSettingsUI.NESettingsUIExtension"
            }
            Panel::Location => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_LocationServices"
            }
            Panel::Region => "x-apple.systempreferences:com.apple.Localization-Settings.extension",
            Panel::Clock => "x-apple.systempreferences:com.apple.Date-Time-Settings.extension",
        }],
    )?;
    #[cfg(windows)]
    run(
        "explorer.exe",
        &[match panel {
            Panel::Network => "ms-settings:network-status",
            Panel::Vpn => "ms-settings:network-vpn",
            Panel::Location => "ms-settings:privacy-location",
            Panel::Region => "ms-settings:regionformatting",
            Panel::Clock => "ms-settings:dateandtime",
        }],
    )?;
    #[cfg(target_os = "linux")]
    {
        let kde = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .contains("KDE");
        let (gnome, plasma) = match panel {
            Panel::Network | Panel::Vpn => ("network", "kcm_networkmanagement"),
            Panel::Location => ("privacy", "kcm_flatpak"),
            Panel::Region => ("region", "kcm_regionandlang"),
            Panel::Clock => ("datetime", "kcm_clock"),
        };
        let mut program = if kde {
            crate::command("/usr/bin/systemsettings")
        } else {
            crate::command("/usr/bin/gnome-control-center")
        };
        program
            .arg(if kde { plasma } else { gnome })
            .spawn()
            .map_err(|_| "Open the corresponding panel in your desktop settings.")?;
    }
    Ok(())
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Settings {
    pub zone: String,
    pub locale: String,
}

pub fn read() -> Settings {
    #[cfg(target_os = "macos")]
    let (zone, locale) = (
        std::fs::read_link("/etc/localtime").ok().and_then(|p| {
            p.to_str()?
                .split_once("/zoneinfo/")
                .map(|(_, v)| v.to_owned())
        }),
        run("/usr/bin/defaults", &["read", "-g", "AppleLocale"]).ok(),
    );
    #[cfg(target_os = "linux")]
    let (zone, locale) = (
        run(
            "/usr/bin/timedatectl",
            &["show", "--property=Timezone", "--value"],
        )
        .ok(),
        run("/usr/bin/localectl", &["status"]).ok().and_then(|s| {
            s.split_whitespace()
                .find_map(|v| v.strip_prefix("LANG=").map(str::to_owned))
        }),
    );
    #[cfg(windows)]
    let (zone, locale) = (
        run("tzutil.exe", &["/g"]).ok(),
        crate::powershell("(Get-Culture).Name").ok(),
    );
    Settings {
        zone: zone.unwrap_or_else(|| "Unavailable".into()),
        locale: locale.unwrap_or_else(|| "Unavailable".into()),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Changes {
    pub profile: Profile,
    pub zone: bool,
    pub locale: bool,
}

impl Changes {
    pub fn apply(self) -> Result<String> {
        if !self.zone && !self.locale {
            return Err("Select at least one change.".into());
        }
        let profile = self.profile;
        if !crate::profiles().any(|p| p.locale == profile.locale) {
            return Err("Unsupported locale.".into());
        }
        #[cfg(windows)]
        let zone = if self.zone {
            windows_timezones::WindowsTimezone::try_from(profile.zone)
                .map_err(|_| "No Windows mapping. Choose the time zone in Settings.")?
                .to_string()
        } else {
            String::new()
        };
        #[cfg(unix)]
        let zone = profile.zone.to_string();

        if self.zone && read().zone != zone {
            #[cfg(target_os = "macos")]
            run(
                "/usr/bin/osascript",
                &[
                    "-e",
                    "on run argv",
                    "-e",
                    r#"do shell script "/usr/sbin/systemsetup -settimezone " & quoted form of (item 1 of argv) with administrator privileges"#,
                    "-e",
                    "end run",
                    &zone,
                ],
            )?;
            #[cfg(target_os = "linux")]
            run("/usr/bin/timedatectl", &["set-timezone", &zone])?;
            #[cfg(windows)]
            run("tzutil.exe", &["/s", &zone])?;
            if read().zone != zone {
                return Err(
                    "Time zone could not be confirmed. Check automatic time zone settings.".into(),
                );
            }
        }

        if self.locale {
            change_locale(profile.locale).map_err(|e| {
                if self.zone {
                    format!("Time zone confirmed. Locale change incomplete. {e}")
                } else {
                    e
                }
            })?;
        }
        Ok(if self.locale {
            "Settings confirmed. Reopen apps or sign out to refresh formats."
        } else {
            "Time zone confirmed."
        }
        .into())
    }
}

fn change_locale(value: &str) -> Result<()> {
    #[cfg(unix)]
    let locale = value.replace('-', "_");
    #[cfg(target_os = "macos")]
    run(
        "/usr/bin/defaults",
        &["write", "-g", "AppleLocale", "-string", &locale],
    )?;
    #[cfg(target_os = "linux")]
    {
        let installed = run("/usr/bin/locale", &["-a"])?;
        let name = installed
            .lines()
            .find(|s| {
                s.replace('-', "")
                    .eq_ignore_ascii_case(&format!("{locale}.utf8"))
            })
            .ok_or("Install this UTF-8 locale in your distribution first.")?;
        run(
            "/usr/bin/localectl",
            &["set-locale", &format!("LANG={name}")],
        )?;
    }
    #[cfg(windows)]
    {
        // value is restricted to the embedded locale table before reaching this function.
        crate::powershell(&format!(
            "$r = [System.Globalization.RegionInfo]::new('{value}'); Set-Culture -CultureInfo '{value}'; Set-WinHomeLocation -GeoId $r.GeoId; if ((Get-WinHomeLocation).GeoId -ne $r.GeoId) {{throw 'region'}}"
        ))?;
    }
    let actual = read().locale;
    if actual
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .replace('_', "-")
        != value
    {
        return Err("The system did not confirm this locale. Check region settings.".into());
    }
    Ok(())
}
