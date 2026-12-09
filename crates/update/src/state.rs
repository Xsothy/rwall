//! `rwall-state.json` (next to wallpaper.toml) and the "when to check / when to tell" rules.
//!
//! The file is shared by rwall.exe and Settings, so every change is load → change → atomic save
//! ([`UpdateState::modify`]). Keys this version doesn't know (from later versions) are kept.

use crate::{is_newer, Manifest};
use serde::{Deserialize, Deserializer, Serialize};
use std::path::{Path, PathBuf};

/// Check again 24 h after a successful check.
pub const CHECK_EVERY_SECS: u64 = 24 * 3600;
/// After a failed check, try again after 1 h.
pub const RETRY_SECS: u64 = 3600;
/// "Later" = 7 days.
pub const LATER_SECS: u64 = 7 * 24 * 3600;

/// The `update` part of rwall-state.json.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    /// Last successful check (Unix seconds).
    pub last_check: Option<u64>,
    /// Last attempt, success or failure (Unix seconds).
    pub last_attempt: Option<u64>,
    /// The manifest from the last successful check. For display only (banner, dot, What's
    /// new): the Update button always fetches and verifies a fresh one.
    #[serde(deserialize_with = "lenient")]
    pub latest: Option<Manifest>,
    /// "Skip this version".
    pub skipped: Option<String>,
    /// "Later": quiet until this time (Unix seconds).
    pub remind_after: Option<u64>,
    /// The version already shown in a Windows notification (one per version).
    pub notified: Option<String>,
    /// Last error, for "Check now" in Settings.
    pub last_error: Option<String>,
    /// "Skip small updates": don't announce one that only changes the last number (0.10.0 ->
    /// 0.10.1). Minor and major updates, and urgent ones (`min_supported`), still show.
    pub skip_patches: bool,
}

/// A cached manifest this version can't read becomes None instead of breaking the whole file.
fn lenient<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Manifest>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).ok())
}

#[derive(Default, Serialize, Deserialize)]
struct StateFile {
    #[serde(default, deserialize_with = "lenient_update")]
    update: UpdateState,
    #[serde(flatten)]
    other: serde_json::Map<String, serde_json::Value>,
}

fn lenient_update<'de, D: Deserializer<'de>>(d: D) -> Result<UpdateState, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

fn read_file(path: &Path) -> StateFile {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

impl UpdateState {
    /// `rwall-state.json` in the folder that holds wallpaper.toml.
    pub fn path_for(config_dir: &Path) -> PathBuf {
        config_dir.join("rwall-state.json")
    }

    /// Load; a missing or broken file gives the defaults.
    pub fn load(path: &Path) -> Self {
        read_file(path).update
    }

    /// Save, keeping the rest of the file. Atomic: temp file + rename.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let _lock = lock(path);
        self.save_locked(path)
    }

    fn save_locked(&self, path: &Path) -> Result<(), String> {
        let mut file = read_file(path);
        file.update = self.clone();
        let json = serde_json::to_vec_pretty(&file).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        std::fs::write(&tmp, json).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("could not save {}: {e}", path.display())
        })
    }

    /// Load, change, save, and return the new state.
    /// rwall.exe and Settings both do this, so it holds a lock across the whole change and
    /// neither can lose the other's change.
    pub fn modify(path: &Path, f: impl FnOnce(&mut UpdateState)) -> Result<UpdateState, String> {
        let _lock = lock(path);
        let mut s = Self::load(path);
        f(&mut s);
        s.save_locked(path)?;
        Ok(s)
    }

    pub fn record_success(&mut self, m: Manifest, now: u64) {
        self.last_check = Some(now);
        self.last_attempt = Some(now);
        self.last_error = None;
        self.latest = Some(m);
    }

    pub fn record_failure(&mut self, error: String, now: u64) {
        self.last_attempt = Some(now);
        self.last_error = Some(error);
    }

    /// "Later": quiet for 7 days.
    pub fn later(&mut self, now: u64) {
        self.remind_after = Some(now + LATER_SECS);
    }

    /// "Skip this version": quiet until a newer one.
    pub fn skip(&mut self, version: &str) {
        self.skipped = Some(version.to_string());
    }
}

/// A lock on `rwall-state.json` shared by rwall.exe and Settings: `rwall-state.json.lock`, held
/// open with no sharing (Windows). The file is deleted when it closes, and Windows frees it if
/// the process dies. If it can't be had within 3 s the change goes ahead without it (the save
/// is still atomic), so a stuck process can never block updates.
struct Lock(#[allow(dead_code)] Option<std::fs::File>);

fn lock(path: &Path) -> Lock {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use std::time::{Duration, Instant};
        const GENERIC_WRITE: u32 = 0x4000_0000;
        const DELETE: u32 = 0x0001_0000;
        const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x0400_0000;
        let lock_path = path.with_extension("json.lock");
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let opened = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .access_mode(GENERIC_WRITE | DELETE)
                .share_mode(0)
                .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
                .open(&lock_path);
            match opened {
                Ok(f) => return Lock(Some(f)),
                Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(15)),
                Err(_) => return Lock(None),
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Lock(None)
    }
}

/// `t` happened at least `secs` ago. A time in the future (clock moved back) counts as long ago,
/// so a wrong clock can't stop checks forever.
fn ago(t: Option<u64>, now: u64, secs: u64) -> bool {
    match t {
        None => true,
        Some(t) if t > now + 3600 => true,
        Some(t) => now.saturating_sub(t) >= secs,
    }
}

/// Is a check due? 24 h after the last success, and at most once an hour while failing.
pub fn due(s: &UpdateState, now: u64) -> bool {
    ago(s.last_check, now, CHECK_EVERY_SECS) && ago(s.last_attempt, now, RETRY_SECS)
}

/// The cached newest version is older than `min_supported` for `current`.
pub fn urgent(s: &UpdateState, current: &str) -> bool {
    s.latest.as_ref().is_some_and(|m| m.is_newer_than(current) && m.is_unsupported(current))
}

/// Show the Settings banner and the widget dot? Newer, not skipped, and "Later" is over.
/// An unsupported version (`min_supported`) ignores Later, but Skip still works.
pub fn offer(s: &UpdateState, current: &str, now: u64) -> bool {
    let Some(m) = &s.latest else { return false };
    if !is_newer(&m.version, current) || s.skipped.as_deref() == Some(m.version.as_str()) {
        return false;
    }
    if s.skip_patches && is_patch_only(&m.version, current) && !urgent(s, current) {
        return false;
    }
    urgent(s, current) || s.remind_after.map_or(true, |r| now >= r || r > now + LATER_SECS + 3600)
}

/// `newer` differs from `current` only in the last number (same major and minor).
pub fn is_patch_only(newer: &str, current: &str) -> bool {
    let mm = |v: &str| v.trim_start_matches('v').split('.').take(2).map(str::to_string).collect::<Vec<_>>();
    let (a, b) = (mm(newer), mm(current));
    a.len() == 2 && a == b
}

#[cfg(test)]
mod patch_tests {
    use super::*;

    #[test]
    fn small_updates_can_be_skipped() {
        assert!(is_patch_only("0.10.1", "0.10.0"));
        assert!(!is_patch_only("0.11.0", "0.10.0"));
        assert!(!is_patch_only("1.10.1", "0.10.0"));
    }
}

/// Show a Windows notification? Like [`offer`], once per version.
pub fn should_notify(s: &UpdateState, current: &str, now: u64) -> bool {
    offer(s, current, now)
        && s.latest.as_ref().is_some_and(|m| s.notified.as_deref() != Some(m.version.as_str()))
}
