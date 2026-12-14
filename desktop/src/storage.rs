//! Where Pasukaba keeps its few settings and its log: %APPDATA%\\KoolHippo\\Pasukaba
//! on Windows (~/Library/Application Support/KoolHippo/Pasukaba on Mac,
//! ~/.local/share/KoolHippo/Pasukaba on Linux). Photos are never stored here.

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h)
            .join("Library/Application Support")
            .join("KoolHippo")
            .join("Pasukaba");
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("KoolHippo").join("Pasukaba")
}

pub fn log_path() -> PathBuf {
    data_dir().join("logs").join("pasukaba.log")
}

pub const SCHEMA: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub lang: Option<Lang>,
    #[serde(default)]
    pub theme: ThemeChoice,
    /// Last document type chosen (a spec id).
    #[serde(default)]
    pub spec: Option<String>,
    #[serde(default)]
    pub last_dir: Option<PathBuf>,
}

impl Settings {
    fn path_in(dir: &Path) -> PathBuf {
        dir.join("settings.json")
    }
    /// Never fails: a missing or damaged file just means default settings.
    pub fn load(dir: &Path) -> Settings {
        match std::fs::read(Self::path_in(dir)) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                log::warn!("settings.json unreadable ({e}); using defaults");
                Settings::default()
            }),
            Err(_) => Settings::default(),
        }
    }
    /// Written to a temp file first, then renamed, so a crash can't leave half a file.
    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let p = Self::path_in(dir);
        let tmp = p.with_extension("json.tmp");
        let mut me = self.clone();
        me.schema = SCHEMA;
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(&me).map_err(std::io::Error::other)?,
        )?;
        std::fs::rename(&tmp, &p)
    }
}

/// Today's date as "YYYY-MM-DD" (UTC), for the six-month photo check.
pub fn today() -> String {
    stamp(now_secs())[..10].to_string()
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Readable UTC time for the log, like "2026-12-13 12:41:07Z" (no extra crates).
pub fn stamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Tiny file logger (one file, trimmed when it gets big). No data leaves the PC.
pub struct FileLog {
    file: std::sync::Mutex<Option<std::fs::File>>,
}

impl log::Log for FileLog {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        if let Ok(mut g) = self.file.lock() {
            if let Some(f) = g.as_mut() {
                use std::io::Write;
                let _ = writeln!(f, "{} {:<5} {}", stamp(now_secs()), r.level(), r.args());
            }
        }
    }
    fn flush(&self) {
        if let Ok(mut g) = self.file.lock() {
            if let Some(f) = g.as_mut() {
                use std::io::Write;
                let _ = f.flush();
            }
        }
    }
}

pub fn init_logging() {
    let p = log_path();
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    if std::fs::metadata(&p)
        .map(|m| m.len() > 1_000_000)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&p, p.with_extension("old.log"));
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .ok();
    let logger = Box::leak(Box::new(FileLog {
        file: std::sync::Mutex::new(file),
    }));
    if log::set_logger(logger).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_log_time() {
        assert_eq!(stamp(0), "1970-01-01 00:00:00Z");
        assert_eq!(stamp(951_782_400), "2000-02-29 00:00:00Z");
        assert_eq!(today().len(), 10);
    }

    #[test]
    fn settings_roundtrip_and_damage() {
        let d = std::env::temp_dir().join(format!("pasukaba-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let s = Settings {
            spec: Some("uk-passport".into()),
            ..Default::default()
        };
        s.save(&d).unwrap();
        assert_eq!(Settings::load(&d).spec.as_deref(), Some("uk-passport"));
        std::fs::write(d.join("settings.json"), b"{broken").unwrap();
        assert!(Settings::load(&d).spec.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
