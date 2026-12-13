use crate::{Profile, Result, network, run};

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

pub enum Outcome {
    Confirmed(String),
    RouteChanged,
}

impl Changes {
    pub fn apply(self, expected: Option<&network::Route>) -> Result<Outcome> {
        let route_changed = || expected.is_some() && network::route().as_ref() != expected;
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

        let current = read();
        let set_zone = self.zone && current.zone != zone;
        let set_locale = self.locale && !matches_locale(&current.locale, profile.locale);
        #[cfg(target_os = "linux")]
        let unavailable = set_locale && installed_locale(profile.locale)?.is_none();
        #[cfg(not(target_os = "linux"))]
        let unavailable = false;
        if route_changed() {
            return Ok(Outcome::RouteChanged);
        }
        if !set_zone && !set_locale {
            return Ok(Outcome::Confirmed(
                "Your system already matches this location.".into(),
            ));
        }
        remember(&current, set_zone, set_locale && !unavailable)?;
        if route_changed() {
            return Ok(Outcome::RouteChanged);
        }
        if set_zone {
            set_timezone(&zone)?;
        }

        if unavailable {
            let prefix = if self.zone {
                "Time zone confirmed. "
            } else {
                ""
            };
            return Ok(Outcome::Confirmed(format!(
                "{prefix}Locale unchanged. Install the {} UTF-8 locale to enable it.",
                profile.locale
            )));
        }
        if set_locale {
            if set_zone && route_changed() {
                return Ok(Outcome::RouteChanged);
            }
            change_locale(profile.locale).map_err(|e| {
                if self.zone {
                    format!("Time zone confirmed. Locale change incomplete. {e}")
                } else {
                    e
                }
            })?;
        }
        Ok(Outcome::Confirmed(
            if set_locale {
                "Settings confirmed. Reopen apps or sign out to refresh formats."
            } else {
                "Time zone confirmed."
            }
            .into(),
        ))
    }
}

fn set_timezone(zone: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    run(
        "/usr/bin/osascript",
        &[
            "-e",
            "on run argv",
            "-e",
            r#"do shell script "/usr/sbin/systemsetup -settimezone " & quoted form of (item 1 of argv) with administrator privileges with prompt ("Meridian needs permission to set the system time zone to " & (item 1 of argv) & ".")"#,
            "-e",
            "end run",
            zone,
        ],
    )?;
    #[cfg(target_os = "linux")]
    run(
        "/usr/bin/busctl",
        &[
            "--system",
            "--allow-interactive-authorization=yes",
            "call",
            "org.freedesktop.timedate1",
            "/org/freedesktop/timedate1",
            "org.freedesktop.timedate1",
            "SetTimezone",
            "sb",
            zone,
            "true",
        ],
    )?;
    #[cfg(windows)]
    if run("tzutil.exe", &["/s", zone]).is_err() {
        // Only elevate the OS time-zone tool with a compiled Windows zone name.
        let name = zone.replace('\'', "''");
        crate::powershell(&format!(
            r#"$p = Start-Process -FilePath 'C:\Windows\System32\tzutil.exe' -ArgumentList '/s "{name}"' -Verb RunAs -Wait -PassThru; if ($p.ExitCode -ne 0) {{ throw 'timezone' }}"#
        ))?;
    }
    if read().zone != zone {
        return Err("Time zone could not be confirmed. Check automatic time zone settings.".into());
    }
    Ok(())
}

fn matches_locale(actual: &str, target: &str) -> bool {
    let same = actual
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .replace('_', "-")
        .eq_ignore_ascii_case(target);
    #[cfg(windows)]
    {
        // A user can change their home region independently of their display culture.
        same && crate::powershell(&format!(
            "(Get-WinHomeLocation).GeoId -eq [System.Globalization.RegionInfo]::new('{target}').GeoId"
        )).is_ok_and(|v| v == "True")
    }
    #[cfg(unix)]
    same
}

#[cfg(target_os = "linux")]
fn installed_locale(value: &str) -> Result<Option<String>> {
    let target = format!("{}.utf8", value.replace('-', "_"));
    Ok(run("/usr/bin/locale", &["-a"])?
        .lines()
        .find(|s| s.replace('-', "").eq_ignore_ascii_case(&target))
        .map(str::to_owned))
}

fn change_locale(value: &str) -> Result<()> {
    write_locale(value, false, None)?;
    if !matches_locale(&read().locale, value) {
        return Err("The system did not confirm this locale. Check region settings.".into());
    }
    Ok(())
}

fn write_locale(value: &str, restore: bool, _region: Option<u32>) -> Result<()> {
    #[cfg(target_os = "macos")]
    let locale = if restore {
        value.to_owned()
    } else {
        value.replace('-', "_")
    };
    #[cfg(target_os = "macos")]
    run(
        "/usr/bin/defaults",
        &["write", "-g", "AppleLocale", "-string", &locale],
    )?;
    #[cfg(target_os = "linux")]
    {
        let name = if restore {
            value.to_owned()
        } else {
            installed_locale(value)?.ok_or("Locale is no longer installed.")?
        };
        run(
            "/usr/bin/busctl",
            &[
                "--system",
                "--allow-interactive-authorization=yes",
                "call",
                "org.freedesktop.locale1",
                "/org/freedesktop/locale1",
                "org.freedesktop.locale1",
                "SetLocale",
                "asb",
                "1",
                &format!("LANG={name}"),
                "true",
            ],
        )?;
    }
    #[cfg(windows)]
    {
        if restore {
            let region = _region.ok_or("Original home region missing.")?;
            crate::powershell(&format!(
                "Set-Culture -CultureInfo '{value}'; Set-WinHomeLocation -GeoId {region}"
            ))?;
            return Ok(());
        }
        // value is restricted to the embedded locale table before reaching this function.
        crate::powershell(&format!(
            "$r = [System.Globalization.RegionInfo]::new('{value}'); Set-Culture -CultureInfo '{value}'; Set-WinHomeLocation -GeoId $r.GeoId; if ((Get-WinHomeLocation).GeoId -ne $r.GeoId) {{throw 'region'}}"
        ))?;
    }
    Ok(())
}

const ORIGINAL: &str = "original-settings.json";

#[derive(Default, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Original {
    pub zone: Option<String>,
    pub locale: Option<String>,
    pub region: Option<u32>,
}

pub fn original() -> Result<Option<Original>> {
    Ok(crate::preferences::read_setting::<Option<Original>>(ORIGINAL)?.flatten())
}

#[cfg(windows)]
fn home_region() -> Result<u32> {
    crate::powershell("(Get-WinHomeLocation).GeoId")?
        .parse()
        .map_err(|_| "Cannot read the Windows home region.".into())
}

impl Original {
    fn validate(&self) -> Result<()> {
        if let Some(zone) = &self.zone {
            #[cfg(unix)]
            let valid = zone.parse::<chrono_tz::Tz>().is_ok();
            #[cfg(windows)]
            let valid = run("tzutil.exe", &["/l"])?.lines().any(|id| {
                id.trim() == zone.trim_end_matches("_dstoff")
                    && !id.is_empty()
                    && !id.starts_with('(')
            });
            if !valid {
                return Err("Unknown original time zone. Review system settings.".into());
            }
        }
        if let Some(value) = &self.locale
            && (value == "Unavailable"
                || !value.starts_with(|c: char| c.is_ascii_alphabetic())
                || !value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_-.@=;".contains(c)))
        {
            return Err("Cannot safely restore the original locale.".into());
        }
        Ok(())
    }

    pub fn restore(&self) -> Result<String> {
        self.validate()?;
        if original()?.as_ref() != Some(self) {
            return Err("Saved settings changed. Review them again.".into());
        }
        if let Some(zone) = &self.zone
            && read().zone != *zone
        {
            set_timezone(zone)?;
        }
        if let Some(locale) = &self.locale {
            write_locale(locale, true, self.region)?;
            if read().locale != *locale {
                return Err(
                    "Locale restoration was not confirmed. Your backup is retained.".into(),
                );
            }
            #[cfg(windows)]
            if Some(home_region()?) != self.region {
                return Err("Home region was not restored. Your backup is retained.".into());
            }
        }
        crate::preferences::write_setting(ORIGINAL, Option::<Original>::None)?;
        Ok("Original settings restored. Automatic changes are off.".into())
    }
}

fn remember(current: &Settings, zone: bool, locale: bool) -> Result<()> {
    let saved = original()?.unwrap_or_default();
    let mut next = saved.clone();
    if zone && next.zone.is_none() {
        next.zone = Some(current.zone.clone());
    }
    if locale && next.locale.is_none() {
        next.locale = Some(current.locale.clone());
        #[cfg(windows)]
        {
            next.region = Some(home_region()?);
        }
    }
    if next != saved {
        next.validate()?;
        crate::preferences::write_setting(ORIGINAL, next)?;
    }
    Ok(())
}
