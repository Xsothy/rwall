//! Internet time for widgets, for PCs whose clock is wrong (dead CMOS battery, broken
//! Windows time sync, blocked w32time). A background thread asks NTP servers (UDP 123) how
//! far the system clock is off, falling back to the `Date` header of a big HTTPS site when
//! UDP is blocked, and asks a time-zone API for the UTC offset of every zone a widget wants.
//! Widgets never touch the network themselves: they only get the corrected time
//! (plugins.rs: `time`, `utc_ms`, `zone`, `sync`).
//!
//! Zone offsets are kept in `nettime-zones.txt` next to the settings file, so other zones
//! still show after a restart without internet (until their next DST change).

use std::collections::HashMap;
use std::net::UdpSocket;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const NTP_SERVERS: [&str; 4] = ["time.cloudflare.com", "time.google.com", "pool.ntp.org", "time.windows.com"];
const HTTP_DATE: [&str; 2] = ["https://www.cloudflare.com/", "https://www.google.com/"];
/// How often the clock is checked again, and how soon after a failure.
const RESYNC: Duration = Duration::from_secs(30 * 60);
const RETRY: Duration = Duration::from_secs(60);
/// Zone offsets are fetched again every hour (DST changes happen on the hour).
const ZONE_REFRESH: Duration = Duration::from_secs(3600);
const ZONE_RETRY: Duration = Duration::from_secs(120);

#[derive(Default)]
struct Zone {
    /// seconds east of UTC; None until known
    offset: Option<i32>,
    fetched: Option<Instant>,
    failed: Option<Instant>,
}

#[derive(Default)]
struct State {
    /// true UTC minus the system clock, in ms
    offset_ms: i64,
    synced: Option<Instant>,
    /// the clock check failed at least once since the last success
    failing: bool,
    source: String,
    zones: HashMap<String, Zone>,
    cache: Option<PathBuf>,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State::default()))
}

/// Start the sync thread (once). `cfg_dir` holds the zone cache.
pub fn start(cfg_dir: Option<PathBuf>) {
    static STARTED: OnceLock<()> = OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    {
        let mut st = state().lock().unwrap();
        st.cache = cfg_dir.map(|d| d.join("nettime-zones.txt"));
        if let Some(text) = st.cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
            for line in text.lines() {
                if let Some((name, off)) = line.split_once('=') {
                    if let (true, Ok(off)) = (valid_zone(name.trim()), off.trim().parse::<i32>()) {
                        st.zones.insert(name.trim().to_string(), Zone { offset: Some(off), ..Default::default() });
                    }
                }
            }
        }
    }
    let _ = std::thread::Builder::new().name("nettime".into()).spawn(run);
}

fn system_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Corrected UTC, ms since 1970.
pub fn utc_ms() -> i64 {
    system_ms() + STATE.get().map_or(0, |s| s.lock().unwrap().offset_ms)
}

/// (synced: 0 never, 1 now ok, 2 synced before but the last check failed; how far the
/// system clock is off in ms; seconds since the last good sync, -1 if never).
pub fn status() -> (i32, i64, i64) {
    let st = state().lock().unwrap();
    match st.synced {
        None => (0, 0, -1),
        Some(t) => (if st.failing { 2 } else { 1 }, st.offset_ms, t.elapsed().as_secs() as i64),
    }
}

/// Seconds east of UTC for Windows' own time zone right now.
pub fn local_offset() -> i32 {
    use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
    let (l, u) = unsafe {
        let (mut l, mut u) = (std::mem::zeroed(), std::mem::zeroed());
        GetSystemTime(&mut u);
        GetLocalTime(&mut l);
        (l, u)
    };
    let secs = |t: &windows_sys::Win32::Foundation::SYSTEMTIME| {
        days_from_civil(t.wYear as i64, t.wMonth as i64, t.wDay as i64) * 86400
            + t.wHour as i64 * 3600
            + t.wMinute as i64 * 60
            + t.wSecond as i64
    };
    // round to 15 minutes: both calls may straddle a second
    let d = secs(&l) - secs(&u);
    ((d as f64 / 900.0).round() * 900.0) as i32
}

/// The offset of `name`: "" / "local" = Windows' zone, "UTC", "UTC+7", "GMT-3:30", or an
/// IANA name like "Asia/Tokyo" (asked from the internet; None until it answers).
pub fn zone_offset(name: &str) -> Option<i32> {
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case("local") {
        return Some(local_offset());
    }
    if let Some(off) = fixed_offset(name) {
        return Some(off);
    }
    if !valid_zone(name) {
        return None;
    }
    let mut st = state().lock().unwrap();
    st.zones.entry(name.to_string()).or_default().offset
}

/// "UTC", "GMT", "UTC+7", "UTC-03:30", "GMT+5:45"
fn fixed_offset(name: &str) -> Option<i32> {
    let up = name.to_ascii_uppercase();
    let rest = up.strip_prefix("UTC").or_else(|| up.strip_prefix("GMT"))?;
    if rest.is_empty() {
        return Some(0);
    }
    let (sign, rest) = match rest.as_bytes()[0] {
        b'+' => (1, &rest[1..]),
        b'-' => (-1, &rest[1..]),
        _ => return None,
    };
    let (h, m) = rest.split_once(':').unwrap_or((rest, "0"));
    let (h, m): (i32, i32) = (h.parse().ok()?, m.parse().ok()?);
    (h <= 14 && m < 60).then_some(sign * (h * 3600 + m * 60))
}

/// IANA-looking names only, so nothing odd ends up in a URL.
fn valid_zone(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "/_-+".contains(c))
        && !name.contains("..")
        && !name.starts_with('/')
}

/// Wall-clock fields for `offset` seconds east of UTC: year, month, day, hour, minute,
/// second, millisecond, weekday (0 = Sunday).
pub fn fields(utc_ms: i64, offset: i32) -> [i32; 8] {
    let ms = utc_ms + offset as i64 * 1000;
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    let weekday = (days + 4).rem_euclid(7); // 1970-01-01 was a Thursday
    [
        y as i32,
        m as i32,
        d as i32,
        (rem / 3_600_000) as i32,
        (rem / 60_000 % 60) as i32,
        (rem / 1000 % 60) as i32,
        (rem % 1000) as i32,
        weekday as i32,
    ]
}

// Howard Hinnant's civil-date algorithms
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

// ---------------- the thread ----------------

fn run() {
    let mut next_sync = Instant::now();
    loop {
        if Instant::now() >= next_sync {
            next_sync = Instant::now() + if sync_clock() { RESYNC } else { RETRY };
        }
        refresh_zones();
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn sync_clock() -> bool {
    let found = NTP_SERVERS
        .iter()
        .find_map(|s| sntp(s).map(|o| (o, format!("NTP {s}"))))
        .or_else(|| HTTP_DATE.iter().find_map(|u| http_date(u).map(|o| (o, format!("HTTPS {u}")))));
    let mut st = state().lock().unwrap();
    match found {
        Some((off, src)) => {
            let first = st.synced.is_none();
            st.offset_ms = off;
            st.synced = Some(Instant::now());
            st.failing = false;
            if first || src != st.source || off.abs() > 2000 {
                crate::log(&format!("time: {src}: the system clock is {} by {:.1} s", if off >= 0 { "behind" } else { "ahead" }, off.abs() as f64 / 1000.0));
            }
            st.source = src;
            true
        }
        None => {
            if !st.failing {
                crate::log("time: no time server answered (offline?); widgets use the system clock for now");
            }
            st.failing = true;
            false
        }
    }
}

/// One SNTP exchange: true time minus system time, in ms.
fn sntp(server: &str) -> Option<i64> {
    const NTP_UNIX: i64 = 2_208_988_800; // seconds from 1900 to 1970
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    sock.connect((server, 123)).ok()?;
    let mut req = [0u8; 48];
    req[0] = 0x23; // version 4, client
    let t1 = system_ms();
    sock.send(&req).ok()?;
    let mut buf = [0u8; 48];
    let n = sock.recv(&mut buf).ok()?;
    let t4 = system_ms();
    if n < 48 || buf[0] & 0x07 != 4 || buf[1] == 0 {
        return None; // not a server reply, or kiss-of-death (stratum 0)
    }
    let ts = |at: usize| -> i64 {
        let s = u32::from_be_bytes(buf[at..at + 4].try_into().unwrap()) as i64;
        let f = u32::from_be_bytes(buf[at + 4..at + 8].try_into().unwrap()) as i64;
        (s - NTP_UNIX) * 1000 + (f * 1000 >> 32)
    };
    let (t2, t3) = (ts(32), ts(40));
    if t3 < 1_600_000_000_000 {
        return None;
    }
    Some(((t2 - t1) + (t3 - t4)) / 2)
}

/// The `Date` header of an HTTPS reply (second precision; for networks that block UDP).
fn http_date(url: &str) -> Option<i64> {
    let t1 = system_ms();
    let resp = ureq::head(url).timeout(Duration::from_secs(5)).call().ok()?;
    let t4 = system_ms();
    let date = parse_http_date(resp.header("date")?)?;
    // the header is truncated to the second: assume the middle of it
    Some(date + 500 - (t1 + t4) / 2)
}

/// "Fri, 13 Nov 2026 10:04:05 GMT" -> ms since 1970
fn parse_http_date(s: &str) -> Option<i64> {
    const MON: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let p: Vec<&str> = s.split_whitespace().collect();
    if p.len() < 5 {
        return None;
    }
    let day: i64 = p[1].parse().ok()?;
    let mon = MON.iter().position(|m| p[2].to_ascii_lowercase().starts_with(m))? as i64 + 1;
    let year: i64 = p[3].parse().ok()?;
    let hms: Vec<i64> = p[4].split(':').filter_map(|v| v.parse().ok()).collect();
    if hms.len() != 3 {
        return None;
    }
    Some((days_from_civil(year, mon, day) * 86400 + hms[0] * 3600 + hms[1] * 60 + hms[2]) * 1000)
}

fn refresh_zones() {
    let due: Vec<String> = {
        let st = state().lock().unwrap();
        st.zones
            .iter()
            .filter(|(_, z)| {
                let fresh = z.fetched.is_some_and(|t| t.elapsed() < ZONE_REFRESH);
                let backoff = z.failed.is_some_and(|t| t.elapsed() < ZONE_RETRY);
                !fresh && !backoff
            })
            .map(|(n, _)| n.clone())
            .collect()
    };
    if due.is_empty() {
        return;
    }
    let mut changed = false;
    for name in due {
        let got = fetch_zone(&name);
        let mut st = state().lock().unwrap();
        let z = st.zones.entry(name.clone()).or_default();
        match got {
            Some(off) => {
                changed |= z.offset != Some(off);
                z.offset = Some(off);
                z.fetched = Some(Instant::now());
                z.failed = None;
            }
            None => {
                if z.failed.is_none() && z.offset.is_none() {
                    crate::log(&format!("time: can't find the time zone \"{name}\" (offline, or not an IANA name like Asia/Tokyo)"));
                }
                z.failed = Some(Instant::now());
            }
        }
    }
    if changed {
        let st = state().lock().unwrap();
        if let Some(p) = &st.cache {
            let mut lines: Vec<String> = st.zones.iter().filter_map(|(n, z)| z.offset.map(|o| format!("{n}={o}"))).collect();
            lines.sort();
            let _ = std::fs::write(p, lines.join("\n") + "\n");
        }
    }
}

/// The zone's current UTC offset in seconds, from timeapi.io, else worldtimeapi.org.
fn fetch_zone(name: &str) -> Option<i32> {
    let get = |url: String| -> Option<serde_json::Value> {
        ureq::get(&url).timeout(Duration::from_secs(6)).call().ok()?.into_json().ok()
    };
    if let Some(v) = get(format!("https://timeapi.io/api/timezone/zone?timeZone={name}")) {
        if let Some(s) = v.pointer("/currentUtcOffset/seconds").and_then(|s| s.as_i64()) {
            return Some(s as i32);
        }
    }
    let v = get(format!("https://worldtimeapi.org/api/timezone/{name}"))?;
    let raw = v.get("raw_offset")?.as_i64()?;
    let dst = v.get("dst_offset").and_then(|d| d.as_i64()).unwrap_or(0);
    Some((raw + dst) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_round_trip_and_weekday() {
        // 2026-11-13 was a Friday
        let ms = days_from_civil(2026, 11, 13) * 86_400_000 + (10 * 3600 + 4 * 60 + 5) * 1000 + 250;
        assert_eq!(fields(ms, 0), [2026, 11, 13, 10, 4, 5, 250, 5]);
        // Tokyo +9: same instant is 19:04 the same day; Honolulu -10: 00:04
        assert_eq!(&fields(ms, 9 * 3600)[..5], &[2026, 11, 13, 19, 4]);
        assert_eq!(&fields(ms, -10 * 3600)[..5], &[2026, 11, 13, 0, 4]);
        // across midnight and a leap day
        let ms = days_from_civil(2028, 2, 29) * 86_400_000 + 23 * 3_600_000;
        assert_eq!(&fields(ms, 3600)[..4], &[2028, 3, 1, 0]);
    }

    #[test]
    fn fixed_offsets_and_names() {
        assert_eq!(fixed_offset("UTC"), Some(0));
        assert_eq!(fixed_offset("utc+7"), Some(7 * 3600));
        assert_eq!(fixed_offset("GMT-03:30"), Some(-(3 * 3600 + 1800)));
        assert_eq!(fixed_offset("UTC+20"), None);
        assert!(valid_zone("America/Argentina/Buenos_Aires"));
        assert!(valid_zone("Etc/GMT+5"));
        assert!(!valid_zone("../etc"));
        assert!(!valid_zone("Asia/Tokyo?x=1"));
    }

    #[test]
    fn http_date_parses() {
        let ms = parse_http_date("Fri, 13 Nov 2026 10:04:05 GMT").unwrap();
        assert_eq!(fields(ms, 0), [2026, 11, 13, 10, 4, 5, 0, 5]);
    }
}

#[cfg(test)]
mod live_tests {
    /// Needs the internet: `cargo test -p rwall live_time -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_time() {
        for s in super::NTP_SERVERS {
            println!("NTP {s}: {:?} ms", super::sntp(s));
        }
        println!("HTTPS date: {:?} ms", super::http_date(super::HTTP_DATE[0]));
        let tokyo = super::fetch_zone("Asia/Tokyo");
        println!("Asia/Tokyo: {tokyo:?} s, America/New_York: {:?} s", super::fetch_zone("America/New_York"));
        assert_eq!(tokyo, Some(9 * 3600));
    }
}
