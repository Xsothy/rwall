//! Updates in Settings: the status for the Updates page and the banner, "Check now", Later /
//! Skip, the `[updates] check` switch, and Update now (fresh signed manifest → download with
//! progress → start the installer → quit). All network goes through rwall-update on this side;
//! the webview never talks to the internet (CSP).

use crate::App;
use rwall_update::{self as upd, UpdateState, CURRENT_VERSION};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, State};
use toml_edit::DocumentMut;

/// Check on opening Settings when the last attempt is at least this old.
const OPEN_CHECK_SECS: u64 = 3600;
/// Links Settings may open in the browser.
const LINK_PREFIXES: [&str; 2] = ["https://rwall.lorsothy.app/", "https://s3.lorsothy.app/"];

/// Update bits kept for the life of the window.
#[derive(Default)]
pub struct Upd {
    /// An install is running.
    busy: Arc<AtomicBool>,
    /// Cancel the running download.
    cancel: Arc<AtomicBool>,
    /// One check at a time.
    check_lock: Arc<Mutex<()>>,
    /// Started with `--update-now` (handed to the page once).
    update_now: AtomicBool,
}

impl Upd {
    pub fn new(update_now: bool) -> Self {
        Upd { update_now: AtomicBool::new(update_now), ..Default::default() }
    }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------- pure parts

/// `[updates] check` in the document (missing = on).
pub fn check_on(doc: &DocumentMut) -> bool {
    crate::doc::get_b(doc, &["updates", "check"]).unwrap_or(true)
}

/// Write `[updates] check`, keeping the file's comments.
pub fn set_check(doc: &mut DocumentMut, on: bool) {
    crate::doc::set(doc, &["updates", "check"], on);
}

/// Only the RWall site and its downloads, and nothing that could change where the link goes.
pub fn link_allowed(url: &str) -> bool {
    LINK_PREFIXES.iter().any(|p| url.starts_with(p))
        && url.len() < 512
        && !url.contains(['@', '\\', '"', '\'', '<', '>', '`'])
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
        && !url.split(['?', '#']).next().unwrap_or("").split('/').any(|s| s == ".." || s == ".")
}

/// A check error in plain words for the Updates page.
pub fn plain_error(e: &str) -> String {
    let l = e.to_ascii_lowercase();
    if l.contains("no update key") {
        "Update checks are off in this test build.".into()
    } else if l.contains("could not reach") || l.contains("timed out") || l.contains("dns") {
        "Couldn't reach rwall.lorsothy.app. Check your internet connection.".into()
    } else if l.contains("answered") {
        "The update server didn't answer properly. Try again later.".into()
    } else if l.contains("signature") || l.contains("update key") {
        "The update info wasn't signed correctly, so it was ignored.".into()
    } else if l.contains("latest.json") || l.contains("version") || l.contains("url") || l.contains("sha256") || l.contains("size") {
        "The update info couldn't be read. Try again later.".into()
    } else {
        format!("Couldn't check: {e}")
    }
}

/// Is an on-open check due: at least an hour since the last attempt (a time far in the future,
/// from a clock moved back, counts as long ago).
pub fn open_check_due(s: &UpdateState, now: u64) -> bool {
    match s.last_attempt {
        None => true,
        Some(t) if t > now + 3600 => true,
        Some(t) => now.saturating_sub(t) >= OPEN_CHECK_SECS,
    }
}

/// Everything the Updates page, the banner and What's new show.
pub fn status_json(s: &UpdateState, check: bool, placeholder: bool, current: &str, now: u64, busy: bool) -> Value {
    let latest = s.latest.as_ref().map(|m| {
        json!({
            "version": m.version, "date": m.date, "title": m.title, "notes": m.notes, "tips": m.tips,
            "release_url": m.release_url, "message": m.message,
        })
    });
    let newer = s.latest.as_ref().is_some_and(|m| m.is_newer_than(current));
    let live = check && !placeholder;
    json!({
        "current": current,
        "check": check,
        "placeholder": placeholder,
        "latest": latest,
        "newer": newer,
        "offer": live && upd::offer(s, current, now),
        "urgent": live && newer && upd::urgent(s, current),
        "skipped": s.skipped,
        "skip_patches": s.skip_patches,
        // the newest is only a small update (0.0.x) on top of this version
        "patch_only": s.latest.as_ref().is_some_and(|m| upd::is_patch_only(&m.version, current)),
        "last_check": s.last_check,
        "last_attempt": s.last_attempt,
        "last_error": s.last_error.as_deref().map(plain_error),
        "last_error_detail": s.last_error,
        "busy": busy,
        "download_page": upd::DOWNLOAD_PAGE,
        "now": now,
    })
}

// ---------------------------------------------------------------- helpers

fn cfg_dir(app: &App) -> PathBuf {
    let g = app.inner.lock().unwrap();
    g.path.parent().map(Path::to_path_buf).unwrap_or_default()
}

fn state_path(app: &App) -> PathBuf {
    UpdateState::path_for(&cfg_dir(app))
}

fn check_setting(app: &App) -> bool {
    let mut g = app.inner.lock().unwrap();
    g.reload_if_edited();
    check_on(&g.doc)
}

fn status_of(app: &App) -> Value {
    let s = UpdateState::load(&state_path(app));
    status_json(&s, check_setting(app), upd::key_is_placeholder(), CURRENT_VERSION, now(), app.upd.busy.load(Ordering::SeqCst))
}

/// Fetch and record. `only_if_due`: the on-open check, skipped when another check ran within the hour.
fn do_check(path: &Path, lock: &Mutex<()>, only_if_due: bool) {
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    if only_if_due && !open_check_due(&UpdateState::load(path), now()) {
        return;
    }
    let r = upd::fetch_latest();
    let _ = UpdateState::modify(path, |s| match r {
        Ok(m) => s.record_success(m.into_inner(), now()),
        Err(e) => s.record_failure(e, now()),
    });
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn update_status(app: State<App>) -> Value {
    status_of(&app)
}

/// "Check now" (`auto` = false), or the check on opening the window (`auto` = true: only when
/// checks are on and the last attempt is over an hour old).
#[tauri::command]
pub async fn update_check(app: State<'_, App>, auto: Option<bool>) -> Result<Value, String> {
    let auto = auto.unwrap_or(false);
    if upd::key_is_placeholder() || (auto && !check_setting(&app)) {
        return Ok(status_of(&app));
    }
    let path = state_path(&app);
    let lock = app.upd.check_lock.clone();
    tauri::async_runtime::spawn_blocking(move || do_check(&path, &lock, auto))
        .await
        .map_err(|e| e.to_string())?;
    Ok(status_of(&app))
}

#[tauri::command]
pub fn update_later(app: State<App>) -> Result<Value, String> {
    UpdateState::modify(&state_path(&app), |s| s.later(now()))?;
    Ok(status_of(&app))
}

#[tauri::command]
pub fn update_skip(app: State<App>) -> Result<Value, String> {
    UpdateState::modify(&state_path(&app), |s| {
        if let Some(v) = s.latest.as_ref().map(|m| m.version.clone()) {
            s.skip(&v);
        }
    })?;
    Ok(status_of(&app))
}

/// "Skip small updates" (on) in the popup, or the switch on the Updates page (both ways):
/// updates that only change the last number (0.10.0 -> 0.10.1) are not announced.
#[tauri::command]
pub fn update_skip_patches(app: State<App>, on: bool) -> Result<Value, String> {
    UpdateState::modify(&state_path(&app), |s| s.skip_patches = on)?;
    Ok(status_of(&app))
}

/// The "Check for updates" switch: `[updates] check` in wallpaper.toml, comments kept.
#[tauri::command]
pub fn update_set_check(app: State<App>, on: bool) -> Result<Value, String> {
    {
        let mut g = app.inner.lock().unwrap();
        g.reload_if_edited();
        set_check(&mut g.doc, on);
        g.save()?;
    }
    Ok(status_of(&app))
}

/// True once if Settings was started with `--update-now` (from the Windows notification).
#[tauri::command]
pub fn update_now_requested(app: State<App>) -> bool {
    app.upd.update_now.swap(false, Ordering::SeqCst)
}

/// Update now: a fresh signed manifest, the download (progress as `update-progress` events),
/// then the installer, then this window closes. On any error nothing is run.
#[tauri::command]
pub async fn update_install(handle: AppHandle, app: State<'_, App>) -> Result<Value, String> {
    if app.upd.busy.swap(true, Ordering::SeqCst) {
        return Err("An update is already being downloaded.".into());
    }
    app.upd.cancel.store(false, Ordering::SeqCst);
    let path = state_path(&app);
    let cancel = app.upd.cancel.clone();
    let h = handle.clone();
    let result = tauri::async_runtime::spawn_blocking(move || install(&h, &path, &cancel))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    match result {
        Ok(version) => {
            // the installer closes Settings too; leave a moment for the page to say so
            let h = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(3));
                h.exit(0);
            });
            Ok(json!({ "version": version }))
        }
        Err(e) => {
            app.upd.busy.store(false, Ordering::SeqCst);
            Err(e)
        }
    }
}

fn install(h: &AppHandle, state: &Path, cancel: &AtomicBool) -> Result<String, String> {
    if upd::key_is_placeholder() {
        return Err("Updates can't be installed from this test build.".into());
    }
    let m = upd::fetch_latest().map_err(|e| plain_error(&e))?;
    let _ = UpdateState::modify(state, |s| s.record_success(m.manifest().clone(), now()));
    if !m.is_newer_than(CURRENT_VERSION) {
        return Err("You already have the newest version.".into());
    }
    let mut last = std::time::Instant::now() - Duration::from_secs(1);
    let mut progress = |done: u64, total: u64| {
        if done == total || last.elapsed() >= Duration::from_millis(150) {
            last = std::time::Instant::now();
            let _ = h.emit("update-progress", json!({ "done": done, "total": total }));
        }
    };
    let d = upd::download(&m, &upd::download_dir(), &mut progress, cancel).map_err(|e| {
        if e == "cancelled" { "The update was cancelled.".to_string() } else { format!("The download failed: {e}") }
    })?;
    if cancel.load(Ordering::SeqCst) {
        let _ = std::fs::remove_file(&d.path);
        return Err("The update was cancelled.".into());
    }
    let _ = h.emit("update-launching", json!({ "version": d.version }));
    upd::launch_installer(&d, true).map_err(|e| format!("The installer couldn't start: {e}"))?;
    Ok(d.version.clone())
}

#[tauri::command]
pub fn update_cancel(app: State<App>) {
    app.upd.cancel.store(true, Ordering::SeqCst);
}

/// Open a page on the RWall site in the browser (only rwall.lorsothy.app and s3.lorsothy.app).
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    if !link_allowed(&url) {
        return Err("That link can't be opened from Settings.".into());
    }
    open_url(&url)
}

#[cfg(windows)]
fn open_url(url: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (op, file) = (wide("open"), wide(url));
    let r = unsafe {
        ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
    };
    if r as isize > 32 {
        Ok(())
    } else {
        Err("Couldn't open the browser.".into())
    }
}

#[cfg(not(windows))]
fn open_url(_url: &str) -> Result<(), String> {
    Err("Opening links only works on Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rwall_update::Manifest;

    fn manifest(version: &str, min: Option<&str>) -> Manifest {
        Manifest {
            schema: 1,
            version: version.into(),
            date: "2026-11-28".into(),
            title: "Updates".into(),
            notes: vec!["One".into(), "Two".into()],
            tips: vec!["Open **Updates**".into()],
            release_url: format!("https://rwall.lorsothy.app/releases/{version}"),
            installer_url: format!("https://s3.lorsothy.app/rwall/installers/rwall-setup-{version}.exe"),
            size: 10,
            sha256: "0".repeat(64),
            min_supported: min.map(Into::into),
            message: None,
            patch: None,
        }
    }

    const NOW: u64 = 1_800_000_000;

    #[test]
    fn status_offers_a_newer_version() {
        let mut s = UpdateState::default();
        s.record_success(manifest("0.9.0", None), NOW - 10);
        let v = status_json(&s, true, false, "0.8.0", NOW, false);
        assert_eq!(v["offer"], true);
        assert_eq!(v["newer"], true);
        assert_eq!(v["urgent"], false);
        assert_eq!(v["latest"]["version"], "0.9.0");
        assert_eq!(v["latest"]["tips"][0], "Open **Updates**");
        assert_eq!(v["current"], "0.8.0");
        assert_eq!(v["last_error"], Value::Null);
    }

    #[test]
    fn status_no_offer_when_off_skipped_later_or_current() {
        let mut s = UpdateState::default();
        s.record_success(manifest("0.9.0", None), NOW);
        assert_eq!(status_json(&s, false, false, "0.8.0", NOW, false)["offer"], false);
        assert_eq!(status_json(&s, true, true, "0.8.0", NOW, false)["offer"], false);
        assert_eq!(status_json(&s, true, false, "0.9.0", NOW, false)["offer"], false);
        assert_eq!(status_json(&s, true, false, "0.9.0", NOW, false)["newer"], false);
        let mut later = s.clone();
        later.later(NOW);
        assert_eq!(status_json(&later, true, false, "0.8.0", NOW, false)["offer"], false);
        let mut skipped = s.clone();
        skipped.skip("0.9.0");
        let v = status_json(&skipped, true, false, "0.8.0", NOW, false);
        assert_eq!(v["offer"], false);
        assert_eq!(v["newer"], true);
    }

    #[test]
    fn status_urgent_ignores_later() {
        let mut s = UpdateState::default();
        s.record_success(manifest("0.9.0", Some("0.8.5")), NOW);
        s.later(NOW);
        let v = status_json(&s, true, false, "0.8.0", NOW, false);
        assert_eq!(v["offer"], true);
        assert_eq!(v["urgent"], true);
    }

    #[test]
    fn status_error_in_plain_words() {
        let mut s = UpdateState::default();
        s.record_failure("could not reach https://rwall.lorsothy.app/update/latest.json: Dns Failed".into(), NOW);
        let v = status_json(&s, true, false, "0.8.0", NOW, false);
        assert_eq!(v["last_error"], "Couldn't reach rwall.lorsothy.app. Check your internet connection.");
        assert!(v["last_error_detail"].as_str().unwrap().contains("Dns"));
        assert_eq!(plain_error("signature check failed: x"), "The update info wasn't signed correctly, so it was ignored.");
        assert_eq!(plain_error("this build has no update key yet"), "Update checks are off in this test build.");
        assert_eq!(plain_error("https://rwall.lorsothy.app/update/latest.json answered 404"), "The update server didn't answer properly. Try again later.");
    }

    #[test]
    fn open_check_waits_an_hour() {
        let mut s = UpdateState::default();
        assert!(open_check_due(&s, NOW));
        s.record_failure("x".into(), NOW - 10);
        assert!(!open_check_due(&s, NOW));
        s.last_attempt = Some(NOW - 3600);
        assert!(open_check_due(&s, NOW));
        s.last_attempt = Some(NOW + 2 * 86400); // clock moved back
        assert!(open_check_due(&s, NOW));
    }

    #[test]
    fn links_only_to_the_rwall_site() {
        assert!(link_allowed("https://rwall.lorsothy.app/releases"));
        assert!(link_allowed("https://rwall.lorsothy.app/releases/0.8.0"));
        assert!(link_allowed("https://s3.lorsothy.app/rwall/installers/rwall-setup-0.8.0.exe"));
        assert!(link_allowed(upd::DOWNLOAD_PAGE));
        for bad in [
            "http://rwall.lorsothy.app/releases",
            "https://rwall.lorsothy.app.evil.com/",
            "https://rwall.lorsothy.app@evil.com/",
            "https://evil.com/https://rwall.lorsothy.app/",
            "https://rwall.lorsothy.app/../x",
            "https://rwall.lorsothy.app/a b",
            "https://rwall.lorsothy.app/a\\b",
            "https://rwall.lorsothy.app/\"x",
            "file:///C:/Windows/System32/calc.exe",
            "rwall.lorsothy.app/releases",
            "",
        ] {
            assert!(!link_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn check_switch_keeps_comments() {
        let mut doc: DocumentMut = crate::config::TEMPLATE.parse().unwrap();
        assert!(check_on(&doc));
        set_check(&mut doc, false);
        let out = doc.to_string();
        assert!(!check_on(&doc));
        assert!(out.contains("# false = never look for updates"), "{out}");
        assert!(out.contains("# RWall looks for a new version once a day"));
        // only that value changed; every comment and blank line is still there
        let before = crate::config::TEMPLATE.replacen("[updates]\ncheck = true", "[updates]\ncheck = false", 1);
        assert_ne!(before, crate::config::TEMPLATE);
        assert_eq!(out, before);
        set_check(&mut doc, true);
        assert_eq!(doc.to_string(), crate::config::TEMPLATE);
    }

    #[test]
    fn check_switch_adds_the_section_when_missing() {
        let mut doc: DocumentMut = "# my file\nfps = 30\n\n[weather]\ncity = \"Paris\" # here\n".parse().unwrap();
        assert!(check_on(&doc));
        set_check(&mut doc, false);
        let out = doc.to_string();
        assert!(out.starts_with("# my file\nfps = 30\n"), "{out}");
        assert!(out.contains("city = \"Paris\" # here"));
        let t: toml::Table = out.parse().unwrap();
        assert_eq!(t["updates"]["check"].as_bool(), Some(false));
        assert!(!check_on(&out.parse().unwrap()));
    }
}
