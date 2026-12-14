use crate::Result;
#[cfg(not(target_os = "android"))]
use crate::{network, preferences};
use serde::Deserialize;
#[cfg(not(target_os = "android"))]
use std::path::{Path, PathBuf};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
#[cfg(not(target_os = "android"))]
const PREF: &str = "update-checks.json";
#[cfg(not(target_os = "android"))]
const API: &str = "https://api.github.com/repos/rezasmind/meridian/releases/latest";
const RELEASES: &str = "https://github.com/rezasmind/meridian/releases";

#[cfg(not(target_os = "android"))]
pub fn automatic() -> Result<bool> {
    Ok(preferences::read_setting(PREF)?.unwrap_or(true))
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
    has_checksums: bool,
}

impl Update {
    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn package(&self) -> Option<&'static str> {
        self.package
    }

    pub fn can_install(&self) -> bool {
        self.package.is_some() && self.has_checksums
    }

    pub fn url(&self, download: bool) -> String {
        if download && let Some(file) = self.package {
            format!("{RELEASES}/download/{}/{file}", self.tag)
        } else {
            format!("{RELEASES}/tag/{}", self.tag)
        }
    }

    pub fn checksums_url(&self) -> String {
        format!("{RELEASES}/download/{}/SHA256SUMS", self.tag)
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

    #[cfg(not(target_os = "android"))]
    pub fn install(&self, vpn_only: bool) -> Result<String> {
        let file = self
            .package
            .ok_or("No matching build for this platform. Open GitHub releases instead.")?;
        if !self.has_checksums {
            return Err("Release checksums are missing. Update aborted.".into());
        }
        let target_path = install_target()?;
        let stage = create_stage_dir()?;
        let sums_path = stage.join("SHA256SUMS");
        let archive_path = stage.join(file);

        let result = (|| -> Result<()> {
            download_file(vpn_only, &self.checksums_url(), &sums_path, 8192)?;
            let sums_text =
                std::fs::read_to_string(&sums_path).map_err(|_| "Cannot read checksums file.")?;
            let expected = expected_sha256(&sums_text, file)?;

            download_file(vpn_only, &self.url(true), &archive_path, 45 * 1024 * 1024)?;
            let actual = sha256_file(&archive_path)?;
            if actual != expected {
                return Err("SHA-256 verification failed. Update aborted.".into());
            }
            apply_and_relaunch(&archive_path, &stage, &target_path)?;
            Ok(())
        })();

        if result.is_err() {
            let _ = std::fs::remove_dir_all(&stage);
        }
        result?;
        Ok(format!(
            "Verified {}. Restarting Meridian…",
            self.tag
        ))
    }
}

#[cfg(not(target_os = "android"))]
fn create_stage_dir() -> Result<PathBuf> {
    let base = std::env::temp_dir().join(format!(
        "meridian-update-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    ));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .recursive(true)
        .create(&base)
        .map_err(|_| "Cannot create temporary update folder.")?;
    Ok(base)
}

#[cfg(not(target_os = "android"))]
fn install_target() -> Result<PathBuf> {
    let exe = std::env::current_exe().map_err(|_| "Cannot locate running executable.")?;
    #[cfg(target_os = "macos")]
    {
        // Expect .../Meridian.app/Contents/MacOS/Meridian
        let app = exe
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .filter(|p| p.extension().is_some_and(|e| e == "app"))
            .ok_or("In-app updates require running Meridian.app.")?;
        Ok(app.to_path_buf())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(exe)
    }
}

#[cfg(not(target_os = "android"))]
fn download_file(vpn_only: bool, url: &str, dest: &Path, limit: usize) -> Result<()> {
    let before = network::route().ok_or("IPv4 route unavailable. Check network settings.")?;
    if vpn_only && !before.tunnel {
        return Err("Waiting for a VPN tunnel before downloading update.".into());
    }
    #[cfg(unix)]
    let make_curl = || crate::command("/usr/bin/curl");
    #[cfg(windows)]
    let make_curl = || crate::command("curl.exe");
    let dest_str = dest.to_str().ok_or("Invalid staging path.")?;

    let attempt = |resolver: &str| {
        make_curl()
            .args([
                "-q",
                "--doh-url",
                "https://cloudflare-dns.com/dns-query",
                "--resolve",
                resolver,
                "--silent",
                "--fail",
                "--location",
                "--max-redirs",
                "5",
                "--ipv4",
                "--noproxy",
                "*",
                "--interface",
                &before.source.to_string(),
                "--max-time",
                "120",
                "--max-filesize",
                &limit.to_string(),
                "--user-agent",
                "Meridian-Updater",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--output",
                dest_str,
                url,
            ])
            .env_remove("CURL_CA_BUNDLE")
            .env_remove("SSL_CERT_FILE")
            .env_remove("SSL_CERT_DIR")
            .output()
            .map_err(|_| "System curl is missing.")
    };

    let mut out = attempt("cloudflare-dns.com:443:1.1.1.1")?;
    if matches!(out.status.code(), Some(6 | 7 | 28 | 45 | 52 | 56)) {
        if network::route().as_ref() != Some(&before) {
            return Err("Connection changed during download. Try again.".into());
        }
        out = attempt("cloudflare-dns.com:443:1.0.0.1")?;
    }
    if !out.status.success() {
        return Err("Could not download update package from GitHub.".into());
    }
    if network::route().as_ref() != Some(&before) {
        return Err("Network changed during download. Update aborted.".into());
    }
    let meta = std::fs::metadata(dest).map_err(|_| "Downloaded file is missing.")?;
    if meta.len() == 0 || meta.len() as usize > limit {
        return Err("Downloaded file size is invalid.".into());
    }
    Ok(())
}

#[cfg(not(target_os = "android"))]
fn sha256_file(path: &Path) -> Result<String> {
    let p = path.to_str().ok_or("Invalid file path.")?;
    #[cfg(target_os = "macos")]
    let raw = crate::run("/usr/bin/shasum", &["-a", "256", p])?;
    #[cfg(target_os = "linux")]
    let raw = crate::run("/usr/bin/sha256sum", &[p])?;
    #[cfg(windows)]
    let raw = {
        let escaped = p.replace('\'', "''");
        crate::powershell(&format!(
            "(Get-FileHash -LiteralPath '{escaped}' -Algorithm SHA256).Hash"
        ))?
    };
    let hash = raw
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Could not compute SHA-256 digest.".into());
    }
    Ok(hash)
}

pub fn expected_sha256(sums: &str, filename: &str) -> Result<String> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        if name.trim_start_matches('*') == filename {
            let lower = hash.to_ascii_lowercase();
            if lower.len() == 64 && lower.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Ok(lower);
            }
            return Err("Invalid SHA-256 entry in SHA256SUMS.".into());
        }
    }
    Err(format!("No checksum found for {filename}."))
}

#[cfg(target_os = "macos")]
fn apply_and_relaunch(archive: &Path, stage: &Path, target_app: &Path) -> Result<()> {
    let extracted = stage.join("extracted");
    std::fs::create_dir_all(&extracted).map_err(|_| "Cannot prepare extraction folder.")?;
    let zip_str = archive.to_str().ok_or("Invalid archive path.")?;
    let ext_str = extracted.to_str().ok_or("Invalid extraction path.")?;
    crate::run("/usr/bin/ditto", &["-x", "-k", zip_str, ext_str])?;

    let new_app = extracted.join("Meridian.app");
    if !new_app.join("Contents/MacOS/Meridian").is_file() {
        return Err("Downloaded archive does not contain Meridian.app.".into());
    }
    let new_str = new_app.to_str().ok_or("Invalid bundle path.")?;
    crate::run("/usr/bin/codesign", &["--verify", "--strict", new_str])
        .map_err(|_| "Downloaded app signature could not be verified.")?;

    let target_str = target_app.to_str().ok_or("Invalid app path.")?;
    let stage_str = stage.to_str().ok_or("Invalid stage path.")?;
    let pid = std::process::id().to_string();

    let script = r#"
pid="$1"
target="$2"
new_app="$3"
stage="$4"
backup="${target}.meridian-old"
i=0
while kill -0 "$pid" 2>/dev/null && [ "$i" -lt 60 ]; do
  sleep 0.2
  i=$((i + 1))
done
rm -rf "$backup"
if [ -e "$target" ]; then
  mv "$target" "$backup" || exit 1
fi
if mv "$new_app" "$target"; then
  rm -rf "$backup" "$stage"
  /usr/bin/xattr -dr com.apple.quarantine "$target" 2>/dev/null || true
  /usr/bin/open -n "$target"
else
  [ -e "$backup" ] && mv "$backup" "$target"
  rm -rf "$stage"
  exit 1
fi
"#;
    crate::command("/bin/sh")
        .args(["-c", script, "meridian-updater", &pid, target_str, new_str, stage_str])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| "Could not start update installer.")?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn apply_and_relaunch(archive: &Path, stage: &Path, target_bin: &Path) -> Result<()> {
    let extracted = stage.join("extracted");
    std::fs::create_dir_all(&extracted).map_err(|_| "Cannot prepare extraction folder.")?;
    let tar_str = archive.to_str().ok_or("Invalid archive path.")?;
    let ext_str = extracted.to_str().ok_or("Invalid extraction path.")?;
    crate::run("/usr/bin/tar", &["-xzf", tar_str, "-C", ext_str])?;

    let new_bin = extracted.join("meridian");
    if !new_bin.is_file() {
        return Err("Downloaded archive does not contain meridian binary.".into());
    }
    let new_str = new_bin.to_str().ok_or("Invalid binary path.")?;
    let target_str = target_bin.to_str().ok_or("Invalid target path.")?;
    let stage_str = stage.to_str().ok_or("Invalid stage path.")?;
    let pid = std::process::id().to_string();

    let script = r#"
pid="$1"
target="$2"
new_bin="$3"
stage="$4"
backup="${target}.meridian-old"
i=0
while kill -0 "$pid" 2>/dev/null && [ "$i" -lt 60 ]; do
  sleep 0.2
  i=$((i + 1))
done
chmod 755 "$new_bin"
mv -f "$target" "$backup" || exit 1
if mv -f "$new_bin" "$target"; then
  rm -rf "$backup" "$stage"
  "$target" >/dev/null 2>&1 &
else
  mv -f "$backup" "$target"
  rm -rf "$stage"
  exit 1
fi
"#;
    crate::command("/bin/sh")
        .args(["-c", script, "meridian-updater", &pid, target_str, new_str, stage_str])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| "Could not start update installer.")?;
    Ok(())
}

#[cfg(windows)]
fn apply_and_relaunch(archive: &Path, stage: &Path, target_exe: &Path) -> Result<()> {
    let extracted = stage.join("extracted");
    std::fs::create_dir_all(&extracted).map_err(|_| "Cannot prepare extraction folder.")?;
    let zip_str = archive.to_str().ok_or("Invalid archive path.")?.replace('\'', "''");
    let ext_str = extracted.to_str().ok_or("Invalid extraction path.")?.replace('\'', "''");
    crate::powershell(&format!(
        "Expand-Archive -LiteralPath '{zip_str}' -DestinationPath '{ext_str}' -Force"
    ))?;

    let new_exe = extracted.join("meridian.exe");
    if !new_exe.is_file() {
        return Err("Downloaded archive does not contain meridian.exe.".into());
    }
    let new_str = new_exe.to_str().ok_or("Invalid binary path.")?.replace('\'', "''");
    let target_str = target_exe.to_str().ok_or("Invalid target path.")?.replace('\'', "''");
    let stage_str = stage.to_str().ok_or("Invalid stage path.")?.replace('\'', "''");
    let pid = std::process::id();

    let script = format!(
        r#"$pidToWait = {pid}; $target = '{target_str}'; $newBin = '{new_str}'; $stage = '{stage_str}'; $bak = "$target.meridian-old"; for ($i=0; $i -lt 60; $i++) {{ if (-not (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 200 }}; if (Test-Path -LiteralPath $bak) {{ Remove-Item -LiteralPath $bak -Force -ErrorAction SilentlyContinue }}; Move-Item -LiteralPath $target -Destination $bak -Force; try {{ Move-Item -LiteralPath $newBin -Destination $target -Force; Remove-Item -LiteralPath $bak -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue; Start-Process -FilePath $target }} catch {{ if (Test-Path -LiteralPath $bak) {{ Move-Item -LiteralPath $bak -Destination $target -Force }}; Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue }}"#
    );
    crate::command(r"WindowsPowerShell\v1.0\powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| "Could not start update installer.")?;
    Ok(())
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
    let has_checksums = release
        .assets
        .iter()
        .any(|a| a.name == "SHA256SUMS" && a.state == "uploaded");
    Ok(Some(Update {
        tag,
        package,
        has_checksums,
    }))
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
        let body = r#"{"tag_name":"v1.0.0","draft":false,"prerelease":false,"assets":[{"name":"Meridian-android.apk","state":"uploaded","browser_download_url":"https://invalid.example"},{"name":"SHA256SUMS","state":"uploaded"}]}"#;
        let target = package("android", "aarch64");
        let update = parse(body, "0.2.3", target).unwrap().unwrap();
        assert_eq!(
            update.url(true),
            format!("{RELEASES}/download/v1.0.0/Meridian-android.apk")
        );
        assert!(update.can_install());
        let missing = parse(&body.replace("uploaded", "new"), "0.2.3", target)
            .unwrap()
            .unwrap();
        assert_eq!(missing.url(true), format!("{RELEASES}/tag/v1.0.0"));
        assert!(!missing.can_install());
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
    fn checksum_parser_validates_exact_entries() {
        let sums = "fc9c2f1c63ed62510a9c078ff9128b9f46de05697a22cd3c3044e72666c32040  Meridian-macos-arm64.zip\n032f348a3047666d4b652c3f7abaa8dbcaa5b6e372fc894cb71c2a8da3e5a358 *Meridian-android.apk\n";
        assert_eq!(
            expected_sha256(sums, "Meridian-macos-arm64.zip").unwrap(),
            "fc9c2f1c63ed62510a9c078ff9128b9f46de05697a22cd3c3044e72666c32040"
        );
        assert_eq!(
            expected_sha256(sums, "Meridian-android.apk").unwrap(),
            "032f348a3047666d4b652c3f7abaa8dbcaa5b6e372fc894cb71c2a8da3e5a358"
        );
        assert!(expected_sha256(sums, "missing.zip").is_err());
        assert!(expected_sha256("not-a-hash  Meridian-macos-arm64.zip", "Meridian-macos-arm64.zip").is_err());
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
