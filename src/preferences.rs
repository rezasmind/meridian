use crate::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Automation {
    pub zone: bool,
    pub locale: bool,
    pub vpn_only: bool,
    pub firefox: bool,
    pub share_city: bool,
}

impl Default for Automation {
    fn default() -> Self {
        Self {
            zone: true,
            locale: true,
            vpn_only: false,
            firefox: false,
            share_city: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mode {
    Manual,
    Automatic(Automation),
}

fn directory() -> Result<PathBuf> {
    #[cfg(target_os = "macos")]
    let base = std::env::home_dir().map(|p| p.join("Library/Application Support"));
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "linux")]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::home_dir().map(|p| p.join(".config")));
    base.filter(|p| p.is_absolute())
        .map(|p| p.join("Meridian"))
        .ok_or_else(|| "Your settings folder is unavailable.".into())
}

const NAME: &str = "automation-v1.json";

pub fn load() -> Result<Option<Mode>> {
    let file = directory()?.join(NAME);
    match fs::symlink_metadata(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Ok(m) if m.is_file() && m.len() < 1024 => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if m.permissions().mode() & 0o022 != 0 {
                    return Err("Settings are writable by others. Please review setup.".into());
                }
            }
        }
        _ => return Err("Could not safely load settings. Please review setup.".into()),
    }
    let bytes = fs::read(file).map_err(|_| "Cannot read your settings.")?;
    let mode = serde_json::from_slice(&bytes).map_err(|_| "Settings invalid. Review setup.")?;
    if let Mode::Automatic(a) = mode
        && !a.zone
        && !a.locale
    {
        return Err("Select at least one system setting.".into());
    }
    Ok(Some(mode))
}

pub fn save(mode: Mode) -> Result<()> {
    let dir = directory()?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .recursive(true)
        .create(&dir)
        .map_err(|_| "Cannot create settings folder.")?;
    let mut file =
        tempfile::NamedTempFile::new_in(&dir).map_err(|_| "Cannot create preferences.")?;
    let bytes = serde_json::to_vec(&mode).map_err(|_| "Could not encode preferences.")?;
    file.write_all(&bytes)
        .and_then(|_| file.as_file().sync_all())
        .map_err(|_| "Cannot write preferences.")?;
    file.persist(dir.join(NAME))
        .map_err(|_| "Could not save preferences. Previous startup choice remains in effect.")?;
    Ok(())
}
