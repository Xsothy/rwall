//! Network rules, copied from rwall-update: User-Agent `RWall` (no version), no redirects, no
//! cookies, size caps, sha256 while streaming into a `.part` file, then rename.

use crate::catalog::{url_ok, valid_id, Item};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(crate) fn agent(read_timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .user_agent(rwall_update::USER_AGENT)
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(read_timeout)
        .redirects(0)
        .build()
}

fn net_error(url: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("{url} answered {code}"),
        ureq::Error::Transport(t) => format!("could not reach {url}: {t}"),
    }
}

pub(crate) fn get_limited(agent: &ureq::Agent, url: &str, max: u64) -> Result<Vec<u8>, String> {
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Download `item` into `dir` as `<id>.zip` and return that path. Only a URL on the allowed
/// host and folder for its kind is fetched. The size must be exactly `item.size` and the
/// sha256 must match the catalog. `progress(done, total)` is called as bytes arrive; set
/// `cancel` to stop. On every error the partial file is deleted and nothing is left behind.
/// (An older `<id>.zip` is replaced only after the new one checked out.)
///
/// The file is named `<id>.zip` on purpose: Settings' widget importer uses the zip's file
/// name as the widget id when widget.toml sits at the zip root.
pub fn download_item(
    item: &Item,
    dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<PathBuf, String> {
    if !url_ok(item.kind, &item.url) {
        return Err(format!("{} is not an allowed download address", item.url));
    }
    download_from(&item.url, item, dir, progress, cancel)
}

/// Same, from any URL, with no host check (tests only).
#[doc(hidden)]
pub fn download_from(
    url: &str,
    item: &Item,
    dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<PathBuf, String> {
    if !valid_id(&item.id) {
        return Err("bad id".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
    let final_path = dir.join(format!("{}.zip", item.id));
    let part = dir.join(format!("{}.zip.part{}", item.id, std::process::id()));
    let result = (|| {
        let resp = agent(Duration::from_secs(60)).get(url).call().map_err(|e| net_error(url, e))?;
        if resp.status() != 200 {
            return Err(format!("{url} answered {}", resp.status()));
        }
        if let Some(len) = resp.header("Content-Length").and_then(|v| v.trim().parse::<u64>().ok()) {
            if len != item.size {
                return Err(format!("the server's file is {len} bytes, expected {}", item.size));
            }
        }
        let mut reader = resp.into_reader().take(item.size + 1);
        let mut file =
            std::fs::File::create(&part).map_err(|e| format!("could not write {}: {e}", part.display()))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        progress(0, item.size);
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".to_string());
            }
            let n = reader.read(&mut buf).map_err(|e| format!("download stopped: {e}"))?;
            if n == 0 {
                break;
            }
            done += n as u64;
            if done > item.size {
                return Err("the download is bigger than expected".to_string());
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| format!("could not write the download: {e}"))?;
            progress(done, item.size);
        }
        file.sync_all().map_err(|e| format!("could not write the download: {e}"))?;
        drop(file);
        if done != item.size {
            return Err(format!("the download stopped at {done} of {} bytes", item.size));
        }
        if hex(&hasher.finalize()) != item.sha256 {
            return Err("the download doesn't match its checksum".to_string());
        }
        let _ = std::fs::remove_file(&final_path);
        std::fs::rename(&part, &final_path).map_err(|e| format!("could not save the download: {e}"))?;
        Ok(final_path.clone())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}
