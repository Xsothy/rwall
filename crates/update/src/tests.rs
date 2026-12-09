use super::*;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

const JSON: &[u8] = include_bytes!("../tests/data/latest.json");
const SIG: &[u8] = include_bytes!("../tests/data/latest.json.sig");
const TEST_KEY: &str = include_str!("../tests/data/test-only.pub");
const INSTALLER: &[u8] = include_bytes!("../tests/data/installer.bin");

fn sample() -> Manifest {
    Manifest::from_json(JSON).unwrap()
}

// ------------------------------------------------------------ versions

#[test]
fn versions_parse_and_compare_numerically() {
    assert_eq!(Version::parse("0.8.0").unwrap().to_string(), "0.8.0");
    assert_eq!(Version::parse(" 1.2.3 ").unwrap(), Version { major: 1, minor: 2, patch: 3 });
    for bad in ["", "1.2", "1.2.3.4", "1..3", "a.b.c", "+1.2.3", "1.2.-3", "v1.2.3", "1.2.3-beta"] {
        assert!(Version::parse(bad).is_err(), "{bad} should be refused");
    }
    assert!(is_newer("0.10.0", "0.9.0"));
    assert!(is_newer("1.0.0", "0.99.99"));
    assert!(is_newer("0.8.1", "0.8.0"));
    assert!(!is_newer("0.8.0", "0.8.0"));
    assert!(!is_newer("0.7.0", "0.8.0"));
    assert!(!is_newer("junk", "0.1.0"));
}

// ------------------------------------------------------------ manifest

#[test]
fn manifest_reads_the_test_vector_and_ignores_unknown_fields() {
    let m = sample();
    assert_eq!(m.version, "9.9.0");
    assert_eq!(m.size, INSTALLER.len() as u64);
    assert_eq!(m.min_supported.as_deref(), Some("0.5.0"));
    assert_eq!(m.installer_file_name(), "rwall-setup-9.9.0.exe");
}

fn with(f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let mut v: serde_json::Value = serde_json::from_slice(JSON).unwrap();
    f(&mut v);
    serde_json::to_vec(&v).unwrap()
}

#[test]
fn manifest_optional_fields_may_be_missing() {
    let json = with(|v| {
        for k in ["date", "title", "notes", "tips", "min_supported", "message"] {
            v.as_object_mut().unwrap().remove(k);
        }
    });
    let m = Manifest::from_json(&json).unwrap();
    assert!(m.notes.is_empty() && m.min_supported.is_none());
}

#[test]
fn manifest_refuses_bad_values() {
    let cases: Vec<(&str, serde_json::Value)> = vec![
        ("schema", 2.into()),
        ("version", "0.8".into()),
        ("min_supported", "x".into()),
        ("release_url", "https://evil.example/releases".into()),
        ("release_url", "http://rwall.lorsothy.app/releases/1".into()),
        ("installer_url", "https://evil.example/rwall-setup.exe".into()),
        ("installer_url", "https://s3.lorsothy.app.evil.example/rwall-setup.exe".into()),
        ("installer_url", "https://s3.lorsothy.app@evil.example/rwall-setup.exe".into()),
        ("installer_url", "https://s3.lorsothy.app/../x/rwall-setup.exe".into()),
        ("installer_url", "https://s3.lorsothy.app/rwall/setup.zip".into()),
        ("installer_url", "https://s3.lorsothy.app/a b.exe".into()),
        ("size", 0.into()),
        ("size", (201u64 * 1024 * 1024).into()),
        ("sha256", "abc".into()),
        ("sha256", "z".repeat(64).into()),
    ];
    for (key, value) in cases {
        let json = with(|v| v[key] = value.clone());
        assert!(Manifest::from_json(&json).is_err(), "{key} = {value} should be refused");
    }
    for key in ["schema", "version", "release_url", "installer_url", "size", "sha256"] {
        let json = with(|v| {
            v.as_object_mut().unwrap().remove(key);
        });
        assert!(Manifest::from_json(&json).is_err(), "missing {key} should be refused");
    }
    assert!(Manifest::from_json(&vec![b' '; 65 * 1024]).is_err());
    assert!(Manifest::from_json(b"not json").is_err());
}

#[test]
fn installer_file_name_is_always_safe() {
    let mut m = sample();
    m.installer_url = "https://s3.lorsothy.app/x/..%2F..%2Fevil.exe".into();
    let name = m.installer_file_name();
    assert!(!name.contains(['/', '\\', '%']), "{name}");
    m.installer_url = "https://s3.lorsothy.app/x/.exe".into();
    assert_eq!(m.installer_file_name(), "rwall-setup-9.9.0.exe");
}

#[test]
fn unsupported_means_older_than_min_supported() {
    let m = sample(); // min_supported 0.5.0
    assert!(m.is_unsupported("0.4.9"));
    assert!(!m.is_unsupported("0.5.0"));
    assert!(!m.is_unsupported("0.7.0"));
}

// ------------------------------------------------------------ signatures

#[test]
fn signature_from_the_node_script_verifies() {
    let m = verify_signed_with(JSON, SIG, TEST_KEY).unwrap();
    assert_eq!(m.version, "9.9.0");
}

#[test]
fn signature_with_crlf_files_still_verifies() {
    let sig = String::from_utf8(SIG.to_vec()).unwrap().replace('\n', "\r\n");
    let key = TEST_KEY.replace('\n', "\r\n");
    assert!(verify_signed_with(JSON, sig.as_bytes(), &key).is_ok());
}

#[test]
fn tampered_manifest_is_refused() {
    let mut json = JSON.to_vec();
    let at = json.windows(5).position(|w| w == b"9.9.0").unwrap();
    json[at] = b'8';
    assert!(verify_signed_with(&json, SIG, TEST_KEY).is_err());
    // Even whitespace counts.
    let mut json = JSON.to_vec();
    json.push(b'\n');
    assert!(verify_signed_with(&json, SIG, TEST_KEY).is_err());
}

#[test]
fn tampered_trusted_comment_is_refused() {
    let sig = String::from_utf8(SIG.to_vec()).unwrap().replace("timestamp:", "timestamp:1");
    assert!(verify_signed_with(JSON, sig.as_bytes(), TEST_KEY).is_err());
}

#[test]
fn wrong_key_missing_or_garbage_signature_is_refused() {
    // A different key: flip a byte of the raw key (keeps the same key id, so it reaches Ed25519).
    let lines: Vec<&str> = TEST_KEY.lines().collect();
    let mut raw = base64_decode(lines[1]);
    raw[20] ^= 1;
    let other = format!("{}\n{}\n", lines[0], base64_encode(&raw));
    assert!(verify_signed_with(JSON, SIG, &other).is_err());
    assert!(verify_signed_with(JSON, b"", TEST_KEY).is_err());
    assert!(verify_signed_with(JSON, b"untrusted comment: x\nAAAA\n", TEST_KEY).is_err());
    assert!(verify_signed_with(JSON, &[0xff, 0xfe], TEST_KEY).is_err());
}

#[test]
fn placeholder_key_refuses_everything() {
    let placeholder = "untrusted comment: minisign public key PLACEHOLDER\nRWQAAAA=\n";
    assert!(verify_signed_with(JSON, SIG, placeholder).is_err());
    assert!(fetch_latest_from("http://127.0.0.1:9/x", "http://127.0.0.1:9/y", placeholder)
        .unwrap_err()
        .contains("no update key"));
}

#[test]
fn built_in_key_is_a_valid_key_or_the_placeholder() {
    if key_is_placeholder() {
        assert!(verify_signed(JSON, SIG).is_err());
    } else {
        minisign_verify::PublicKey::decode(PUBLIC_KEY.trim()).expect("built-in key must parse");
        // The real key must never accept the test-only signature.
        assert!(verify_signed(JSON, SIG).is_err());
    }
}

// Tiny base64 so the tests need no extra crate.
const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.trim().bytes().filter(|&c| c != b'=') {
        acc = (acc << 6) | B64.iter().position(|&b| b == c).unwrap() as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}
fn base64_encode(b: &[u8]) -> String {
    let mut out = String::new();
    for chunk in b.chunks(3) {
        let n = chunk.iter().fold(0u32, |a, &x| (a << 8) | x as u32) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

// ------------------------------------------------------------ state + rules

const NOW: u64 = 1_800_000_000;

fn state_with(version: &str) -> UpdateState {
    let mut m = sample();
    m.version = version.into();
    UpdateState { latest: Some(m), ..Default::default() }
}

#[test]
fn due_rules() {
    let mut s = UpdateState::default();
    assert!(due(&s, NOW), "never checked");
    s.record_success(sample(), NOW - 23 * 3600);
    assert!(!due(&s, NOW), "checked 23 h ago");
    s.record_success(sample(), NOW - 25 * 3600);
    assert!(due(&s, NOW), "checked 25 h ago");
    s.record_failure("x".into(), NOW - 1800);
    assert!(!due(&s, NOW), "failed 30 min ago: wait for the hour");
    s.record_failure("x".into(), NOW - 2 * 3600);
    assert!(due(&s, NOW), "failed 2 h ago");
    let mut s = UpdateState::default();
    s.record_failure("x".into(), NOW - 1800);
    assert!(!due(&s, NOW), "first try failed 30 min ago");
    // Clock moved back a week: don't stay silent forever.
    s.record_success(sample(), NOW + 7 * 24 * 3600);
    assert!(due(&s, NOW));
}

#[test]
fn small_updates_are_quiet_when_skipped() {
    let mut s = state_with("0.9.1");
    s.skip_patches = true;
    assert!(!offer(&s, "0.9.0", NOW), "0.9.0 -> 0.9.1 is small");
    assert!(!should_notify(&s, "0.9.0", NOW));
    assert!(offer(&s, "0.8.0", NOW), "0.8.0 -> 0.9.1 is not");
    s.skip_patches = false;
    assert!(offer(&s, "0.9.0", NOW), "switched back on");
}

#[test]
fn offer_and_notify_rules() {
    let s = state_with("0.9.0");
    assert!(offer(&s, "0.8.0", NOW));
    assert!(should_notify(&s, "0.8.0", NOW));
    assert!(!offer(&s, "0.9.0", NOW), "same version");
    assert!(!offer(&s, "0.10.0", NOW), "already newer");
    assert!(!offer(&UpdateState::default(), "0.8.0", NOW), "nothing cached");

    let mut n = s.clone();
    n.notified = Some("0.9.0".into());
    assert!(offer(&n, "0.8.0", NOW), "banner still shows after the notification");
    assert!(!should_notify(&n, "0.8.0", NOW), "one notification per version");

    let mut l = s.clone();
    l.later(NOW);
    assert!(!offer(&l, "0.8.0", NOW + 6 * 24 * 3600), "later = quiet for 7 days");
    assert!(offer(&l, "0.8.0", NOW + 7 * 24 * 3600));

    let mut k = s.clone();
    k.skip("0.9.0");
    assert!(!offer(&k, "0.8.0", NOW), "skipped");
    let mut k2 = k.clone();
    k2.latest.as_mut().unwrap().version = "0.9.1".into();
    assert!(offer(&k2, "0.8.0", NOW), "skip lasts until the next version");
}

#[test]
fn unsupported_ignores_later_but_not_skip() {
    let mut s = state_with("0.9.0"); // min_supported 0.5.0
    s.later(NOW);
    assert!(!offer(&s, "0.6.0", NOW + 3600));
    assert!(urgent(&s, "0.4.0"));
    assert!(offer(&s, "0.4.0", NOW + 3600), "unsupported ignores Later");
    s.skip("0.9.0");
    assert!(!offer(&s, "0.4.0", NOW + 3600), "but Skip still works");
}

#[test]
fn state_file_round_trip_keeps_other_keys_and_survives_junk() {
    let dir = std::env::temp_dir().join(format!("rwall-update-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = UpdateState::path_for(&dir);
    assert_eq!(path.file_name().unwrap(), "rwall-state.json");

    assert_eq!(UpdateState::load(&path), UpdateState::default(), "missing file");
    std::fs::write(&path, b"{ broken").unwrap();
    assert_eq!(UpdateState::load(&path), UpdateState::default(), "broken file");

    // A later version's keys survive our saves; a cached manifest we can't read is dropped.
    std::fs::write(
        &path,
        br#"{"usage": {"asked": true}, "update": {"skipped": "0.9.0", "latest": {"schema": 7}, "future": 1}}"#,
    )
    .unwrap();
    let s = UpdateState::load(&path);
    assert_eq!(s.skipped.as_deref(), Some("0.9.0"));
    assert!(s.latest.is_none());
    let s = UpdateState::modify(&path, |s| s.record_success(sample(), NOW)).unwrap();
    assert_eq!(s.last_check, Some(NOW));
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(v["usage"]["asked"], true);
    assert_eq!(UpdateState::load(&path), s);
    let leftovers: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).collect();
    assert_eq!(leftovers.len(), 1, "no temp files left");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn two_writers_at_once_lose_nothing() {
    let dir = std::env::temp_dir().join(format!("rwall-update-lock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = UpdateState::path_for(&dir);
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let path = path.clone();
            std::thread::spawn(move || {
                for _ in 0..25 {
                    UpdateState::modify(&path, |s| s.last_attempt = Some(s.last_attempt.unwrap_or(0) + 1)).unwrap();
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(UpdateState::load(&path).last_attempt, Some(100), "every change kept");
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).collect();
    assert_eq!(left.len(), 1, "no lock or temp file left");
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------ network (local server)

#[derive(Clone)]
struct Reply {
    status: u16,
    body: Vec<u8>,
    content_length: Option<usize>,
}

fn ok(body: &[u8]) -> Reply {
    Reply { status: 200, body: body.to_vec(), content_length: Some(body.len()) }
}

/// Serves `routes` on 127.0.0.1; records every request head it gets.
fn serve(routes: HashMap<&'static str, Reply>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen2 = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                head.push_str(&line);
            }
            let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
            seen2.lock().unwrap().push(head);
            let reply = routes.get(path.as_str()).cloned().unwrap_or(Reply {
                status: 404,
                body: b"nope".to_vec(),
                content_length: Some(4),
            });
            let mut out = format!("HTTP/1.1 {} X\r\nConnection: close\r\n", reply.status);
            if let Some(n) = reply.content_length {
                out.push_str(&format!("Content-Length: {n}\r\n"));
            }
            out.push_str("\r\n");
            let _ = stream.write_all(out.as_bytes());
            let _ = stream.write_all(&reply.body);
        }
    });
    (base, seen)
}

#[test]
fn fetch_verifies_and_sends_nothing_about_the_user() {
    let (base, seen) = serve(HashMap::from([("/latest.json", ok(JSON)), ("/latest.json.sig", ok(SIG))]));
    let m = fetch_latest_from(&format!("{base}/latest.json"), &format!("{base}/latest.json.sig"), TEST_KEY).unwrap();
    assert_eq!(m.version, "9.9.0");
    for head in seen.lock().unwrap().iter() {
        let lower = head.to_ascii_lowercase();
        assert!(lower.contains("user-agent: rwall\r\n"), "{head}");
        assert!(!lower.contains("cookie"), "{head}");
        assert!(!lower.contains(CURRENT_VERSION), "no version sent: {head}");
        assert!(!head.lines().next().unwrap().contains('?'), "no query: {head}");
    }
}

#[test]
fn fetch_fails_on_bad_signature_404_or_huge_file() {
    let mut bad = JSON.to_vec();
    bad.push(b' ');
    let (base, _) = serve(HashMap::from([
        ("/tampered.json", ok(&bad)),
        ("/latest.json.sig", ok(SIG)),
        ("/huge.json", ok(&vec![b' '; 70 * 1024])),
    ]));
    let sig = format!("{base}/latest.json.sig");
    assert!(fetch_latest_from(&format!("{base}/tampered.json"), &sig, TEST_KEY).is_err());
    assert!(fetch_latest_from(&format!("{base}/missing.json"), &sig, TEST_KEY).unwrap_err().contains("404"));
    assert!(fetch_latest_from(&format!("{base}/huge.json"), &sig, TEST_KEY).unwrap_err().contains("too big"));
    assert!(fetch_latest_from("http://127.0.0.1:9/latest.json", &sig, TEST_KEY).is_err(), "no server");
}

fn temp_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rwall-dl-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn files_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default()
}

#[test]
fn download_checks_size_and_sha256() {
    let mut wrong = INSTALLER.to_vec();
    wrong[100] ^= 1;
    let mut longer = INSTALLER.to_vec();
    longer.push(0);
    let (base, _) = serve(HashMap::from([
        ("/good.exe", ok(INSTALLER)),
        ("/wrong.exe", ok(&wrong)),
        ("/short.exe", ok(&INSTALLER[..1000])),
        ("/long-nolen.exe", Reply { status: 200, body: longer, content_length: None }),
    ]));
    let m = sample();
    let never = AtomicBool::new(false);

    let dir = temp_dir("good");
    let mut last = (0, 0);
    let d = download_from(&format!("{base}/good.exe"), &m, &dir, &mut |a, b| last = (a, b), &never).unwrap();
    assert_eq!(last, (m.size, m.size));
    assert_eq!(std::fs::read(&d.path).unwrap(), INSTALLER);
    assert_eq!(files_in(&dir), vec!["rwall-setup-9.9.0.exe".to_string()]);
    assert_eq!(installer_args(Path::new("C:\\t\\x.log"), true).last().unwrap(), "/WHATSNEW=1");
    let _ = std::fs::remove_dir_all(&dir);

    for (path, why) in [
        ("/wrong.exe", "checksum"),
        ("/short.exe", "bytes"),
        ("/long-nolen.exe", "bigger"),
        ("/missing.exe", "404"),
    ] {
        let dir = temp_dir("bad");
        let err = download_from(&format!("{base}{path}"), &m, &dir, &mut |_, _| {}, &never).unwrap_err();
        assert!(err.contains(why), "{path}: {err}");
        assert!(files_in(&dir).is_empty(), "{path} left files behind: {:?}", files_in(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn download_can_be_cancelled_and_leaves_nothing() {
    let (base, _) = serve(HashMap::from([("/good.exe", ok(INSTALLER))]));
    let dir = temp_dir("cancel");
    let cancel = AtomicBool::new(true);
    let err = download_from(&format!("{base}/good.exe"), &sample(), &dir, &mut |_, _| {}, &cancel).unwrap_err();
    assert_eq!(err, "cancelled");
    assert!(files_in(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn launch_refuses_a_file_changed_after_download() {
    let (base, _) = serve(HashMap::from([("/good.exe", ok(INSTALLER))]));
    let dir = temp_dir("launch");
    let never = AtomicBool::new(false);
    let d = download_from(&format!("{base}/good.exe"), &sample(), &dir, &mut |_, _| {}, &never).unwrap();
    let mut bytes = INSTALLER.to_vec();
    bytes[0] ^= 1;
    std::fs::write(&d.path, bytes).unwrap();
    assert!(launch_installer(&d, false).unwrap_err().contains("changed"));
    std::fs::remove_file(&d.path).unwrap();
    assert!(launch_installer(&d, false).unwrap_err().contains("gone"));
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------ patch (0.9.4)

#[test]
fn patch_is_picked_only_from_its_version() {
    let mut m = sample();
    assert!(!m.pick("0.9.4").patch, "no patch listed: the full installer");
    m.patch = Some(Patch {
        url: "https://s3.lorsothy.app/rwall/installers/rwall-update-9.9.0.exe".into(),
        size: 7,
        sha256: "ab".repeat(32),
        from: "0.9.4".into(),
    });
    let json = serde_json::to_vec(&m).unwrap();
    let back = Manifest::from_json(&json).unwrap();
    assert_eq!(back.patch, m.patch);
    let p = back.pick("0.9.4");
    assert!(p.patch);
    assert_eq!((p.size, p.url), (7, "https://s3.lorsothy.app/rwall/installers/rwall-update-9.9.0.exe"));
    assert!(back.pick("1.0.0").patch);
    assert!(!back.pick("0.9.3").patch, "older than from: the full installer");
    assert_eq!(back.pick("0.9.3").size, back.size);
    assert!(!back.pick("junk").patch);
}

#[test]
fn bad_patches_refuse_the_manifest() {
    for (url, size, sha, from) in [
        ("https://evil.example/rwall-update.exe", 7, "ab".repeat(32), "0.9.4"),
        ("https://s3.lorsothy.app/rwall/installers/rwall-update.zip", 7, "ab".repeat(32), "0.9.4"),
        ("https://s3.lorsothy.app/rwall/installers/rwall-update.exe", 0, "ab".repeat(32), "0.9.4"),
        ("https://s3.lorsothy.app/rwall/installers/rwall-update.exe", 7, "xy".repeat(32), "0.9.4"),
        ("https://s3.lorsothy.app/rwall/installers/rwall-update.exe", 7, "ab".repeat(32), "0.9"),
    ] {
        let mut m = sample();
        m.patch = Some(Patch { url: url.into(), size, sha256: sha, from: from.into() });
        assert!(Manifest::from_json(&serde_json::to_vec(&m).unwrap()).is_err(), "{url} {size} {from}");
    }
}
