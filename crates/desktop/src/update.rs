//! The wallpaper's update check (docs/update-system.md): a background thread that asks the
//! website once a day whether a newer RWall is out, a Windows notification once per version,
//! and the "update ready" dot on the weather widget.
//!
//! Privacy: rwall_update does the network part and sends nothing about the person.
//! Settings does not borrow this file.

use rwall_update::{UpdateState, AUMID, CURRENT_VERSION};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The first check waits this long after the wallpaper starts (not at sign-in).
const FIRST_DELAY: Duration = Duration::from_secs(4 * 60);
/// Then the thread wakes this often and checks only when one is due (rwall_update::due).
const WAKE_EVERY: Duration = Duration::from_secs(30 * 60);

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `rwall-state.json` next to the settings file.
fn state_path(cfg_path: &Path) -> PathBuf {
    UpdateState::path_for(cfg_path.parent().unwrap_or(Path::new("")))
}

/// Should the thread ask the website now? Only when checks are on, this build has a real
/// update key, and a check is due.
fn should_check(enabled: bool, placeholder_key: bool, state: &UpdateState, now: u64) -> bool {
    enabled && !placeholder_key && rwall_update::due(state, now)
}

/// Show the dot on the weather widget? Checks on and a newer version is offered.
pub fn dot_wanted(cfg_path: &Path) -> bool {
    crate::config::updates_enabled(cfg_path)
        && rwall_update::offer(&UpdateState::load(&state_path(cfg_path)), CURRENT_VERSION, unix_now())
}

/// Start the background check. Never panics into the wallpaper; errors go to the log.
pub fn start(cfg_path: PathBuf) {
    let spawned = std::thread::Builder::new().name("update-check".into()).spawn(move || {
        std::thread::sleep(FIRST_DELAY);
        // the shown notification stays alive here so its buttons keep working
        let mut toast: Option<toast::Shown> = None;
        loop {
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check_once(&cfg_path, &mut toast)));
            if run.is_err() {
                crate::log("update check: stopped by an error, trying again later");
            }
            std::thread::sleep(WAKE_EVERY);
        }
    });
    if let Err(e) = spawned {
        crate::log(&format!("update check: could not start: {e}"));
    }
}

fn check_once(cfg_path: &Path, toast: &mut Option<toast::Shown>) {
    let path = state_path(cfg_path);
    let now = unix_now();
    let enabled = crate::config::updates_enabled(cfg_path);
    if !should_check(enabled, rwall_update::key_is_placeholder(), &UpdateState::load(&path), now) {
        return;
    }
    let state = match rwall_update::fetch_latest() {
        Ok(m) => {
            let m = m.into_inner();
            UpdateState::modify(&path, |s| s.record_success(m, now))
        }
        Err(e) => {
            crate::log(&format!("update check: {e}"));
            if let Err(e) = UpdateState::modify(&path, |s| s.record_failure(e, now)) {
                crate::log(&format!("update check: {e}"));
            }
            return;
        }
    };
    let state = match state {
        Ok(s) => s,
        Err(e) => {
            crate::log(&format!("update check: {e}"));
            return;
        }
    };
    if !rwall_update::should_notify(&state, CURRENT_VERSION, now) {
        return;
    }
    let Some(m) = state.latest.clone() else { return };
    // mark it as told first, so a notification can never repeat for this version
    let version = m.version.clone();
    if let Err(e) = UpdateState::modify(&path, |s| s.notified = Some(version)) {
        crate::log(&format!("update check: {e}"));
        return;
    }
    crate::log(&format!("update check: RWall {} is out", m.version));
    let urgent = rwall_update::urgent(&state, CURRENT_VERSION);
    let xml = toast_xml(&m.version, &m.notes, urgent);
    match toast::show(&xml, cfg_path.to_path_buf()) {
        Ok(t) => *toast = Some(t),
        // the dot and the Settings banner still tell them
        Err(e) => crate::log(&format!("update notification: {e}")),
    }
}

/// What a click on the notification does.
#[derive(Debug, PartialEq)]
enum Action {
    /// the notification itself: Settings on the Updates page
    Open,
    /// "Update": Settings on the Updates page, starting the update
    UpdateNow,
    /// "Later": quiet for 7 days
    Later,
}

fn action(arg: &str) -> Action {
    match arg {
        "update" => Action::UpdateNow,
        "later" => Action::Later,
        _ => Action::Open,
    }
}

fn act(cfg_path: &Path, arg: &str) {
    let result = match action(arg) {
        Action::Open => crate::open_settings(cfg_path, Some("updates"), &[]),
        Action::UpdateNow => crate::open_settings(cfg_path, Some("updates"), &["--update-now"]),
        Action::Later => UpdateState::modify(&state_path(cfg_path), |s| s.later(unix_now())).map(|_| ()),
    };
    if let Err(e) = result {
        crate::log(&format!("update notification: {e}"));
    }
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// One line of the notification, kept short.
fn short(s: &str) -> String {
    const MAX: usize = 110;
    let s = s.trim();
    if s.chars().count() <= MAX {
        s.to_string()
    } else {
        let cut: String = s.chars().take(MAX - 1).collect();
        format!("{}\u{2026}", cut.trim_end())
    }
}

/// The lines under the title: the first one or two notes, or the "no longer supported" text.
fn toast_lines(notes: &[String], urgent: bool) -> Vec<String> {
    let notes = notes.iter().map(|n| short(n)).filter(|n| !n.is_empty());
    if urgent {
        std::iter::once("Your version is no longer supported. Please update.".to_string()).chain(notes.take(1)).collect()
    } else {
        notes.take(2).collect()
    }
}

/// The notification's XML: "RWall X is out", a line or two, and the Update and Later buttons.
fn toast_xml(version: &str, notes: &[String], urgent: bool) -> String {
    let mut texts = format!("<text>RWall {} is out</text>", xml_escape(version));
    for line in toast_lines(notes, urgent) {
        texts.push_str(&format!("<text>{}</text>", xml_escape(&line)));
    }
    format!(
        "<toast launch=\"open\" activationType=\"foreground\">\
         <visual><binding template=\"ToastGeneric\">{texts}</binding></visual>\
         <actions>\
         <action content=\"Update\" arguments=\"update\" activationType=\"foreground\"/>\
         <action content=\"Later\" arguments=\"later\" activationType=\"foreground\"/>\
         </actions></toast>"
    )
}

/// The Windows notification (WinRT). It shows under the AppUserModelID the installer puts on
/// the Start-menu shortcut; clicks come back to this process while it runs.
mod toast {
    use std::path::PathBuf;
    use windows::core::{IInspectable, Interface, HSTRING};
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::{ToastActivatedEventArgs, ToastNotification, ToastNotificationManager};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    /// A shown notification; keep it so its click handler stays registered.
    pub struct Shown(#[allow(dead_code)] ToastNotification);

    pub fn show(xml: &str, cfg_path: PathBuf) -> Result<Shown, String> {
        // WinRT needs COM on this thread (the update thread; harmless when already on)
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let run = || -> windows::core::Result<Shown> {
            let doc = XmlDocument::new()?;
            doc.LoadXml(&HSTRING::from(xml))?;
            let toast = ToastNotification::CreateToastNotification(&doc)?;
            toast.Activated(&TypedEventHandler::new(
                move |_: &Option<ToastNotification>, args: &Option<IInspectable>| {
                    let arg = args
                        .as_ref()
                        .and_then(|a| a.cast::<ToastActivatedEventArgs>().ok())
                        .and_then(|a| a.Arguments().ok())
                        .map(|h| h.to_string())
                        .unwrap_or_default();
                    let cfg = cfg_path.clone();
                    let _ = std::panic::catch_unwind(move || super::act(&cfg, &arg));
                    Ok(())
                },
            ))?;
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(super::AUMID))?.Show(&toast)?;
            Ok(Shown(toast))
        };
        run().map_err(|e| e.message().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rwall_update::Manifest;

    fn manifest(version: &str) -> Manifest {
        Manifest {
            schema: 1,
            version: version.into(),
            date: String::new(),
            title: String::new(),
            notes: vec![],
            tips: vec![],
            release_url: format!("https://rwall.lorsothy.app/releases/{version}"),
            installer_url: format!("https://s3.lorsothy.app/rwall/installers/rwall-setup-{version}.exe"),
            size: 1,
            sha256: "0".repeat(64),
            min_supported: None,
            message: None,
            patch: None,
        }
    }

    #[test]
    fn checks_only_when_on_with_a_real_key_and_due() {
        let fresh = UpdateState::default();
        let now = 1_800_000_000;
        assert!(should_check(true, false, &fresh, now));
        assert!(!should_check(false, false, &fresh, now), "checks turned off");
        assert!(!should_check(true, true, &fresh, now), "no update key yet: no network");
        let just_checked = UpdateState { last_check: Some(now - 60), last_attempt: Some(now - 60), ..Default::default() };
        assert!(!should_check(true, false, &just_checked, now));
        assert!(should_check(true, false, &just_checked, now + 25 * 3600));
        let just_failed = UpdateState { last_attempt: Some(now - 60), ..Default::default() };
        assert!(!should_check(true, false, &just_failed, now));
        assert!(should_check(true, false, &just_failed, now + 3600));
    }

    #[test]
    fn the_notification_says_what_is_new() {
        let notes = vec!["Pictures load faster".to_string(), "A new rain sound".to_string(), "Third".to_string()];
        let xml = toast_xml("0.9.0", &notes, false);
        assert!(xml.contains("<text>RWall 0.9.0 is out</text>"));
        assert!(xml.contains("<text>Pictures load faster</text><text>A new rain sound</text>"));
        assert!(!xml.contains("Third"), "at most two notes");
        assert!(xml.contains("content=\"Update\" arguments=\"update\""));
        assert!(xml.contains("content=\"Later\" arguments=\"later\""));
        assert!(!xml.contains("no longer supported"));
    }

    #[test]
    fn an_unsupported_version_gets_the_stronger_text() {
        let notes = vec!["One".to_string(), "Two".to_string()];
        let lines = toast_lines(&notes, true);
        assert_eq!(lines, vec!["Your version is no longer supported. Please update.".to_string(), "One".to_string()]);
    }

    #[test]
    fn notes_are_escaped_and_kept_short() {
        let long = "x".repeat(300);
        let xml = toast_xml("1.0.0", &["Rain & <snow> \"looks\"\n".to_string(), long, "  ".into()], false);
        assert!(xml.contains("<text>Rain &amp; &lt;snow&gt; &quot;looks&quot;</text>"));
        assert!(xml.contains(&format!("<text>{}\u{2026}</text>", "x".repeat(109))));
        assert_eq!(toast_lines(&["  ".into()], false), Vec::<String>::new(), "blank notes are left out");
        assert_eq!(toast_xml("1.0.0", &[], false).matches("<text>").count(), 1);
    }

    #[test]
    fn clicks_map_to_actions() {
        assert_eq!(action("update"), Action::UpdateNow);
        assert_eq!(action("later"), Action::Later);
        assert_eq!(action("open"), Action::Open);
        assert_eq!(action(""), Action::Open);
    }

    #[test]
    fn the_dot_follows_the_state_file_and_the_setting() {
        let dir = std::env::temp_dir().join(format!("rwall-update-dot-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let cfg = dir.join("wallpaper.toml");
        std::fs::write(&cfg, "[updates]\ncheck = true\n").unwrap();
        assert!(!dot_wanted(&cfg), "no state file: nothing to offer");
        let mut s = UpdateState::default();
        s.record_success(manifest("999.0.0"), unix_now());
        s.save(&state_path(&cfg)).unwrap();
        assert!(dot_wanted(&cfg));
        std::fs::write(&cfg, "[updates]\ncheck = false\n").unwrap();
        assert!(!dot_wanted(&cfg), "checks off: no dot");
        std::fs::write(&cfg, "[updates]\ncheck = true\n").unwrap();
        UpdateState::modify(&state_path(&cfg), |s| s.later(unix_now())).unwrap();
        assert!(!dot_wanted(&cfg), "Later hides it");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
