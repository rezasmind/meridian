#![forbid(unsafe_code)]

#[cfg(not(target_os = "android"))]
pub mod browser;
#[cfg(not(target_os = "android"))]
pub mod network;
#[cfg(not(target_os = "android"))]
pub mod preferences;
#[cfg(not(target_os = "android"))]
pub mod system;
pub mod updates;

use chrono_tz::Tz;
#[cfg(not(target_os = "android"))]
use std::process::Command;

pub type Result<T> = std::result::Result<T, String>;

#[cfg(not(target_os = "android"))]
pub(crate) fn command(path: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new(format!(r"C:\Windows\System32\{path}"));
        cmd.creation_flags(0x08000000);
        cmd
    }
    #[cfg(unix)]
    {
        let mut cmd = Command::new(path);
        cmd.env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
        cmd
    }
}

#[cfg(not(target_os = "android"))]
fn run(path: &str, args: &[&str]) -> Result<String> {
    let result = command(path)
        .args(args)
        .output()
        .map_err(|_| format!("Cannot start {path}. Check that it is installed."))?;
    if !result.status.success() {
        return Err(format!("{path} failed or permission was denied."));
    }
    Ok(String::from_utf8_lossy(&result.stdout).trim().to_owned())
}

#[cfg(windows)]
fn powershell(script: &str) -> Result<String> {
    run(
        r"WindowsPowerShell\v1.0\powershell.exe",
        &[
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("$ErrorActionPreference='Stop'; {script}"),
        ],
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub zone: Tz,
    pub locale: &'static str,
    pub country: &'static str,
}

pub fn profiles() -> impl Iterator<Item = Profile> {
    include_str!("../assets/zones.tsv")
        .lines()
        .filter_map(|line| {
            let (code, zone) = line.split_once('\t')?;
            profile(code, zone)
        })
}

pub fn verified_profile(code: &str, zone: &str) -> Option<Profile> {
    include_str!("../assets/zones.tsv")
        .lines()
        .any(|row| row.split_once('\t') == Some((code, zone)))
        .then(|| profile(code, zone))?
}

fn profile(code: &str, zone: &str) -> Option<Profile> {
    let (locale, country) = include_str!("../assets/locales.tsv")
        .lines()
        .find_map(|line| {
            let (cc, rest) = line.split_once('\t')?;
            (cc == code).then(|| rest.split_once('\t'))?
        })?;
    Some(Profile {
        zone: zone.parse().ok()?,
        locale,
        country,
    })
}
