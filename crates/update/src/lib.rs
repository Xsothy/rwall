//! rwall-update: the update check shared by rwall.exe and rwall Settings.
//! Spec: docs/update-system.md.
//!
//! Privacy: the check is two plain GETs of public files (`latest.json` and its signature),
//! with no query string, no cookies and the User-Agent `RWall` (no version). Everything is
//! compared on the PC.
//!
//! Trust: a manifest is only usable for downloading when its minisign signature checks out
//! against the public key built into RWall ([`VerifiedManifest`]). The installer is then
//! checked against the signed size and sha256 before it runs.

mod state;
pub use state::{due, is_patch_only, offer, should_notify, urgent, UpdateState, LATER_SECS};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fmt;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::time::Duration;

/// The AppUserModelID for Windows toast notifications (also set on the Start-menu shortcut).
pub const AUMID: &str = "dev.sothy.rwall";
/// Where the newest version is described. This URL must never change.
pub const MANIFEST_URL: &str = "https://rwall.lorsothy.app/update/latest.json";
/// The minisign signature of [`MANIFEST_URL`].
pub const SIGNATURE_URL: &str = "https://rwall.lorsothy.app/update/latest.json.sig";
/// Sent on every request instead of ureq's default. Deliberately no version.
pub const USER_AGENT: &str = "RWall";
/// The release page for people whose update failed.
pub const DOWNLOAD_PAGE: &str = "https://rwall.lorsothy.app/releases";

const MAX_MANIFEST: u64 = 64 * 1024;
const MAX_SIGNATURE: u64 = 4 * 1024;
const MAX_INSTALLER: u64 = 200 * 1024 * 1024;
const RELEASE_PREFIX: &str = "https://rwall.lorsothy.app/";
const INSTALLER_PREFIX: &str = "https://s3.lorsothy.app/";

/// The public key built into RWall (minisign format). Until the owner makes the real key it is
/// a placeholder, and every manifest is refused.
pub const PUBLIC_KEY: &str = include_str!("../keys/rwall-update.pub");

/// The version of the program using this crate (the workspace version).
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------- versions

/// A version in x.y.z form, compared numerically (0.10.0 > 0.9.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// Parse "0.8.0". Only digits; exactly three parts.
    pub fn parse(s: &str) -> Result<Self, String> {
        let bad = || format!("not a version (x.y.z): {s:?}");
        let mut parts = s.trim().split('.');
        let mut next = || -> Result<u32, String> {
            let p = parts.next().ok_or_else(bad)?;
            if p.is_empty() || p.len() > 9 || !p.bytes().all(|b| b.is_ascii_digit()) {
                return Err(bad());
            }
            p.parse().map_err(|_| bad())
        };
        let v = Version { major: next()?, minor: next()?, patch: next()? };
        if parts.next().is_some() {
            return Err(bad());
        }
        Ok(v)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

/// `a > b`, false when either isn't a version.
pub fn is_newer(a: &str, b: &str) -> bool {
    matches!((Version::parse(a), Version::parse(b)), (Ok(a), Ok(b)) if a > b)
}

// ---------------------------------------------------------------- manifest

/// `latest.json`, schema 1. Unknown fields are ignored so later schemas don't break 0.8.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: u32,
    pub version: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub title: String,
    /// The first changelog lines.
    #[serde(default)]
    pub notes: Vec<String>,
    /// "Try what's new" steps, shown on the What's new page after updating.
    #[serde(default)]
    pub tips: Vec<String>,
    pub release_url: String,
    pub installer_url: String,
    pub size: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_supported: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The small update-only installer (just the programs), for PCs that already run RWall
    /// `from` or newer. Added in 0.9.4; older versions ignore it and take `installer_url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<Patch>,
}

/// `latest.json` `patch`: an installer that only replaces the programs. It refuses to run
/// where RWall isn't installed, so only an installed RWall `from` or newer downloads it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    pub url: String,
    pub size: u64,
    pub sha256: String,
    /// The oldest installed version it works on (its pictures and other files are the same).
    pub from: String,
}

/// What to download: the full installer or the patch.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick<'a> {
    pub url: &'a str,
    pub size: u64,
    pub sha256: &'a str,
    pub patch: bool,
}

impl Manifest {
    /// Parse and check a manifest. This does NOT check the signature: use [`verify_signed`].
    pub fn from_json(json: &[u8]) -> Result<Self, String> {
        if json.len() as u64 > MAX_MANIFEST {
            return Err(format!("latest.json is too big ({} bytes)", json.len()));
        }
        let mut m: Manifest =
            serde_json::from_slice(json).map_err(|e| format!("latest.json is not valid: {e}"))?;
        m.validate()?;
        m.sha256.make_ascii_lowercase();
        if let Some(p) = &mut m.patch {
            p.sha256.make_ascii_lowercase();
        }
        Ok(m)
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema != 1 {
            return Err(format!("latest.json schema {} is not supported", self.schema));
        }
        Version::parse(&self.version)?;
        if let Some(min) = &self.min_supported {
            Version::parse(min)?;
        }
        if !safe_url(&self.release_url, RELEASE_PREFIX) {
            return Err("release_url is not on rwall.lorsothy.app".into());
        }
        if !safe_url(&self.installer_url, INSTALLER_PREFIX)
            || !self.installer_url.to_ascii_lowercase().ends_with(".exe")
        {
            return Err("installer_url is not an .exe on s3.lorsothy.app".into());
        }
        if self.size == 0 || self.size > MAX_INSTALLER {
            return Err(format!("installer size {} is not allowed", self.size));
        }
        if self.sha256.len() != 64 || !self.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("sha256 is not 64 hex characters".into());
        }
        if let Some(p) = &self.patch {
            Version::parse(&p.from).map_err(|e| format!("patch.from: {e}"))?;
            if !safe_url(&p.url, INSTALLER_PREFIX) || !p.url.to_ascii_lowercase().ends_with(".exe") {
                return Err("patch.url is not an .exe on s3.lorsothy.app".into());
            }
            if p.size == 0 || p.size > MAX_INSTALLER {
                return Err(format!("patch size {} is not allowed", p.size));
            }
            if p.sha256.len() != 64 || !p.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("patch.sha256 is not 64 hex characters".into());
            }
        }
        Ok(())
    }

    /// The installer for a PC running `current`: the patch when it has one that fits
    /// (`current` is `from` or newer), else the full installer.
    pub fn pick(&self, current: &str) -> Pick<'_> {
        match &self.patch {
            Some(p) if Version::parse(current).is_ok() && !is_newer(&p.from, current) => {
                Pick { url: &p.url, size: p.size, sha256: &p.sha256, patch: true }
            }
            _ => Pick { url: &self.installer_url, size: self.size, sha256: &self.sha256, patch: false },
        }
    }

    /// Newer than `current`?
    pub fn is_newer_than(&self, current: &str) -> bool {
        is_newer(&self.version, current)
    }

    /// Is `current` older than `min_supported`? (A stronger message, never a block.)
    pub fn is_unsupported(&self, current: &str) -> bool {
        self.min_supported.as_deref().is_some_and(|min| is_newer(min, current))
    }

    /// The installer's file name, from the URL (letters, digits, `.`, `-`, `_` only).
    pub fn installer_file_name(&self) -> String {
        self.file_name_of(&self.installer_url)
    }

    fn file_name_of(&self, url: &str) -> String {
        let last = url.rsplit('/').next().unwrap_or("");
        let clean: String = last
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
            .collect();
        if clean.to_ascii_lowercase().ends_with(".exe") && clean.len() > 4 && !clean.starts_with('.') {
            clean
        } else {
            format!("rwall-setup-{}.exe", self.version)
        }
    }
}

/// `url` starts with `prefix` (which ends in the host's `/`) and has nothing that could
/// change where it points (no userinfo, backslashes, whitespace, dot segments).
fn safe_url(url: &str, prefix: &str) -> bool {
    let Some(rest) = url.strip_prefix(prefix) else { return false };
    !rest.is_empty()
        && url.len() < 512
        && !rest.contains(['@', '\\', '#', '?'])
        && !rest.chars().any(|c| c.is_whitespace() || c.is_control())
        && !rest.split('/').any(|seg| seg == ".." || seg == ".")
}

/// A manifest whose signature checked out against the built-in key. Only these can be used
/// to download and run an installer.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedManifest(Manifest);

impl VerifiedManifest {
    pub fn manifest(&self) -> &Manifest {
        &self.0
    }
    pub fn into_inner(self) -> Manifest {
        self.0
    }
}

impl std::ops::Deref for VerifiedManifest {
    type Target = Manifest;
    fn deref(&self) -> &Manifest {
        &self.0
    }
}

/// True when the built-in key is still the placeholder (no updates possible yet).
pub fn key_is_placeholder() -> bool {
    PUBLIC_KEY.contains("PLACEHOLDER")
}

/// Check `sig` (minisign .sig text) over `json` with the built-in key, then parse.
pub fn verify_signed(json: &[u8], sig: &[u8]) -> Result<VerifiedManifest, String> {
    verify_signed_with(json, sig, PUBLIC_KEY)
}

/// Same as [`verify_signed`] with another public key file's text (tests).
pub fn verify_signed_with(json: &[u8], sig: &[u8], public_key: &str) -> Result<VerifiedManifest, String> {
    if public_key.contains("PLACEHOLDER") {
        return Err("this build has no update key yet".into());
    }
    let key = minisign_verify::PublicKey::decode(public_key.trim())
        .map_err(|e| format!("built-in update key is not valid: {e}"))?;
    let sig = std::str::from_utf8(sig).map_err(|_| "signature is not text".to_string())?;
    let sig = minisign_verify::Signature::decode(sig.trim())
        .map_err(|e| format!("signature is not valid: {e}"))?;
    // allow_legacy = false: only prehashed ("ED") signatures.
    key.verify(json, &sig, false)
        .map_err(|e| format!("signature check failed: {e}"))?;
    Manifest::from_json(json).map(VerifiedManifest)
}

// ---------------------------------------------------------------- network

fn agent(read_timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .user_agent(USER_AGENT)
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(read_timeout)
        .redirects(0)
        .build()
}

fn get_limited(agent: &ureq::Agent, url: &str, max: u64) -> Result<Vec<u8>, String> {
    let resp = agent.get(url).call().map_err(|e| net_error(url, e))?;
    if resp.status() != 200 {
        return Err(format!("{url} answered {}", resp.status()));
    }
    let mut buf = Vec::new();
    resp.into_reader()
        .take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("could not read {url}: {e}"))?;
    if buf.len() as u64 > max {
        return Err(format!("{url} is too big"));
    }
    Ok(buf)
}

fn net_error(url: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("{url} answered {code}"),
        ureq::Error::Transport(t) => format!("could not reach {url}: {t}"),
    }
}

/// Download and verify the newest manifest from the website.
pub fn fetch_latest() -> Result<VerifiedManifest, String> {
    fetch_latest_from(MANIFEST_URL, SIGNATURE_URL, PUBLIC_KEY)
}

/// [`fetch_latest`] from other URLs / with another key (tests).
pub fn fetch_latest_from(json_url: &str, sig_url: &str, public_key: &str) -> Result<VerifiedManifest, String> {
    if public_key.contains("PLACEHOLDER") {
        // Don't even ask the server: nothing could be trusted.
        return Err("this build has no update key yet".into());
    }
    let agent = agent(Duration::from_secs(20));
    let json = get_limited(&agent, json_url, MAX_MANIFEST)?;
    let sig = get_limited(&agent, sig_url, MAX_SIGNATURE)?;
    verify_signed_with(&json, &sig, public_key)
}

/// A downloaded installer whose size and sha256 matched the signed manifest.
#[derive(Debug, Clone)]
pub struct Downloaded {
    pub path: PathBuf,
    pub version: String,
    size: u64,
    sha256: String,
}

/// Download the installer named by a verified manifest into `dir`, checking size and sha256:
/// the small patch when it fits this version ([`Manifest::pick`]), else the full installer.
/// `progress(done, total)` is called as bytes arrive. Set `cancel` to stop; the partial file is
/// removed. On any error nothing is left behind.
pub fn download(
    m: &VerifiedManifest,
    dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Downloaded, String> {
    let p = m.pick(CURRENT_VERSION);
    let (url, size, sha) = (p.url.to_string(), p.size, p.sha256.to_string());
    download_pick(&url, &url, size, &sha, m, dir, progress, cancel)
}

#[cfg(test)]
fn download_from(
    url: &str,
    m: &Manifest,
    dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Downloaded, String> {
    download_pick(url, &m.installer_url, m.size, &m.sha256, m, dir, progress, cancel)
}

/// `url` is fetched; `named` gives the file its name (the same URL, except in tests).
#[allow(clippy::too_many_arguments)]
fn download_pick(
    url: &str,
    named: &str,
    size: u64,
    sha256: &str,
    m: &Manifest,
    dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Downloaded, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
    let final_path = dir.join(m.file_name_of(named));
    let part = final_path.with_extension(format!("part{}", std::process::id()));
    let result = (|| {
        let resp = agent(Duration::from_secs(60))
            .get(url)
            .call()
            .map_err(|e| net_error(url, e))?;
        if resp.status() != 200 {
            return Err(format!("{url} answered {}", resp.status()));
        }
        if let Some(len) = resp.header("Content-Length").and_then(|v| v.trim().parse::<u64>().ok()) {
            if len != size {
                return Err(format!("the server's file is {len} bytes, expected {}", size));
            }
        }
        let mut reader = resp.into_reader().take(size + 1);
        let mut file = std::fs::File::create(&part).map_err(|e| format!("could not write {}: {e}", part.display()))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        progress(0, size);
        loop {
            if cancel.load(AtomicOrdering::Relaxed) {
                return Err("cancelled".to_string());
            }
            let n = reader.read(&mut buf).map_err(|e| format!("download stopped: {e}"))?;
            if n == 0 {
                break;
            }
            done += n as u64;
            if done > size {
                return Err("the download is bigger than expected".to_string());
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| format!("could not write the download: {e}"))?;
            progress(done, size);
        }
        file.sync_all().map_err(|e| format!("could not write the download: {e}"))?;
        drop(file);
        if done != size {
            return Err(format!("the download stopped at {done} of {} bytes", size));
        }
        let got = hex(&hasher.finalize());
        if got != sha256 {
            return Err("the download doesn't match its signed checksum".to_string());
        }
        let _ = std::fs::remove_file(&final_path);
        std::fs::rename(&part, &final_path).map_err(|e| format!("could not save the download: {e}"))?;
        Ok(Downloaded { path: final_path.clone(), version: m.version.clone(), size, sha256: got })
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// sha256 of a file, lowercase hex.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("could not open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

/// The arguments for a silent install. `/WHATSNEW=1` makes the installer open Settings on the
/// What's new page afterwards.
pub fn installer_args(log: &Path, whatsnew: bool) -> Vec<String> {
    let mut args = vec![
        "/VERYSILENT".to_string(),
        "/SUPPRESSMSGBOXES".to_string(),
        "/NORESTART".to_string(),
        format!("/LOG={}", log.display()),
    ];
    if whatsnew {
        args.push("/WHATSNEW=1".to_string());
    }
    args
}

/// Check the downloaded installer once more (size + sha256, right before it runs), then start it
/// silently and detached. The installer stops rwall.exe and Settings, installs, and restarts the
/// wallpaper, so the caller should exit soon after this returns Ok.
pub fn launch_installer(d: &Downloaded, whatsnew: bool) -> Result<(), String> {
    let meta = std::fs::metadata(&d.path).map_err(|e| format!("the download is gone: {e}"))?;
    if meta.len() != d.size || sha256_file(&d.path)? != d.sha256 {
        return Err("the download changed after it was checked".into());
    }
    let log = d.path.with_extension("log");
    let mut cmd = std::process::Command::new(&d.path);
    cmd.args(installer_args(&log, whatsnew));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    cmd.spawn().map(|_| ()).map_err(|e| format!("could not start the installer: {e}"))
}

/// Where downloads go: `%TEMP%\rwall-update`.
pub fn download_dir() -> PathBuf {
    std::env::temp_dir().join("rwall-update")
}

#[cfg(test)]
mod tests;
