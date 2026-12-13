use crate::Result;
#[cfg(not(target_os = "android"))]
use crate::{network, preferences};
use serde::Deserialize;

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
#[cfg(not(target_os = "android"))]
const PREF: &str = "update-checks.json";
#[cfg(not(target_os = "android"))]
const API: &str = "https://api.github.com/repos/rezasmind/meridian/releases/latest";
const RELEASES: &str = "https://github.com/rezasmind/meridian/releases";

#[cfg(not(target_os = "android"))]
pub fn automatic() -> Result<bool> {
    Ok(preferences::read_setting(PREF)?.unwrap_or(false))
}

#[cfg(not(target_os = "android"))]
pub fn save(enabled: bool) -> Result<()> {
    preferences::write_setting(PREF, enabled)
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    tag: String,
    package: Option<&'static str>,
}

impl Update {
    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn package(&self) -> Option<&'static str> {
        self.package
    }

    pub fn url(&self, download: bool) -> String {
        if download && let Some(file) = self.package {
            format!("{RELEASES}/download/{}/{file}", self.tag)
        } else {
            format!("{RELEASES}/tag/{}", self.tag)
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn open(&self, download: bool) -> Result<()> {
        let url = self.url(download);
        #[cfg(target_os = "macos")]
        let program = "/usr/bin/open";
        #[cfg(target_os = "linux")]
        let program = "/usr/bin/xdg-open";
        #[cfg(windows)]
        let program = "explorer.exe";
        crate::run(program, &[&url]).map(|_| ())
    }
}

fn package(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("android", _) => Some("Meridian-android.apk"),
        ("macos", "aarch64") => Some("Meridian-macos-arm64.zip"),
        ("windows", "x86_64") => Some("Meridian-windows-x64.zip"),
        ("linux", "aarch64") => Some("Meridian-linux-arm64.tar.gz"),
        ("linux", "x86_64") => Some("Meridian-linux-x64.tar.gz"),
        ("macos", "x86_64") => Some("Meridian-macos-x64.zip"),
        ("windows", "aarch64") => Some("Meridian-windows-arm64.zip"),
        _ => None,
    }
}

fn version(text: &str) -> Option<[u64; 3]> {
    let mut parts = text.split('.');
    let mut result = [0; 3];
    for n in &mut result {
        let part = parts.next()?;
        *n = part.parse().ok()?;
        if n.to_string() != part {
            return None;
        }
    }
    parts.next().is_none().then_some(result)
}

fn parse(body: &str, current: &str, target: Option<&'static str>) -> Result<Option<Update>> {
    let invalid = "GitHub returned an invalid stable release.";
    let release: Release = serde_json::from_str(body).map_err(|_| invalid)?;
    let tag = release.tag_name;
    let latest = tag.strip_prefix('v').and_then(version).ok_or(invalid)?;
    if release.draft || release.prerelease {
        return Err(invalid.into());
    }
    if latest <= version(current).ok_or("Unknown installed version.")? {
        return Ok(None);
    }
    // Never open URLs supplied by release metadata.
    let package = target.filter(|file| {
        release
            .assets
            .iter()
            .any(|a| a.name == *file && a.state == "uploaded")
    });
    Ok(Some(Update { tag, package }))
}

#[cfg(not(target_os = "android"))]
pub fn check(vpn_only: bool) -> Result<Option<Update>> {
    let (_, body) = network::get(vpn_only, API, 262144)?;
    available(&body)
}

pub fn available(body: &str) -> Result<Option<Update>> {
    parse(
        body,
        CURRENT,
        package(std::env::consts::OS, std::env::consts::ARCH),
    )
}

#[cfg(not(target_os = "android"))]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_uses_only_the_official_apk_or_release_page() {
        let body = r#"{"tag_name":"v1.0.0","draft":false,"prerelease":false,"assets":[{"name":"Meridian-android.apk","state":"uploaded","browser_download_url":"https://invalid.example"}]}"#;
        let target = package("android", "aarch64");
        let update = parse(body, "0.2.3", target).unwrap().unwrap();
        assert_eq!(
            update.url(true),
            format!("{RELEASES}/download/v1.0.0/Meridian-android.apk")
        );
        let missing = parse(&body.replace("uploaded", "new"), "0.2.3", target)
            .unwrap()
            .unwrap();
        assert_eq!(missing.url(true), format!("{RELEASES}/tag/v1.0.0"));
    }

    #[test]
    fn stable_versions_and_platform_assets() {
        let body = r#"{"tag_name":"v0.10.0","draft":false,"prerelease":false,"assets":[{"name":"Meridian-windows-x64.zip","state":"uploaded","browser_download_url":"https://invalid.example"}]}"#;
        let win = package("windows", "x86_64");
        let update = parse(body, "0.9.9", win).unwrap().unwrap();
        assert_eq!(update.package(), Some("Meridian-windows-x64.zip"));
        for os in ["linux", "macos"] {
            let other = parse(body, "0.9.9", package(os, "aarch64"))
                .unwrap()
                .unwrap();
            assert_eq!(other.package(), None);
        }
        for current in ["0.10.0", "1.0.0"] {
            assert_eq!(parse(body, current, win), Ok(None));
        }
        for tag in ["v0.11.0/..", "v1.0.0-beta", "v01.2.3", "v1.2.3.4"] {
            assert!(parse(&body.replace("v0.10.0", tag), "0.1.0", win).is_err());
        }
        assert!(parse(&body.replace("false", "true"), "0.1.0", win).is_err());
    }

    #[test]
    #[ignore = "contacts GitHub and Cloudflare"]
    fn live_release() {
        let (_, body) = network::get(false, API, 262144).unwrap();
        for (os, arch) in [
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("linux", "aarch64"),
        ] {
            let target = package(os, arch).unwrap();
            let update = parse(&body, "0.0.0", Some(target)).unwrap().unwrap();
            assert_eq!(update.package(), Some(target));
        }
        parse(&body, CURRENT, None).unwrap();
    }
}
