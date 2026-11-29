use super::*;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

// ------------------------------------------------------------ helpers

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn temp(name: &str) -> PathBuf {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("rwall-packs-test-{}-{n}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 7) as u8, (y * 5) as u8, 90]));
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn make_zip(path: &Path, entries: &[(&str, Vec<u8>)]) {
    let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in entries {
        if name.ends_with('/') {
            w.add_directory(*name, opts).unwrap();
        } else {
            w.start_file(*name, opts).unwrap();
            w.write_all(data).unwrap();
        }
    }
    w.finish().unwrap();
}

fn toml_for(id: &str, version: &str, extra_scene: &str) -> String {
    format!(
        "format = 1\n[theme]\nid = \"{id}\"\nname = \"Test {id}\"\nauthor = \"Me\"\nversion = \"{version}\"\n\
         [scene]\nday = \"day.png\"\ndawn = \"dawn.png\"\nmask = \"mask.png\"\n{extra_scene}"
    )
}

/// A good pack's entries: theme.toml, day, dawn, mask.
fn good_entries(id: &str) -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("theme.toml", toml_for(id, "1.0.0", "horizon = 40\n").into_bytes()),
        ("day.png", png(32, 18)),
        ("dawn.png", png(32, 18)),
        ("mask.png", png(16, 9)),
    ]
}

fn item_for(kind: Kind, id: &str, version: &str, body: &[u8]) -> Item {
    let (prefix, dir) = if kind == Kind::Theme { (THEME_PREFIX, "themes") } else { (WIDGET_PREFIX, "widgets") };
    let file = format!("rwall-{}-{id}-{version}.zip", kind.word());
    let _ = dir;
    Item {
        id: id.into(),
        name: format!("Name {id}"),
        author: "Me".into(),
        version: version.into(),
        blurb: "A blurb.".into(),
        url: format!("{prefix}{file}"),
        file,
        size: body.len() as u64,
        sha256: hex(&Sha256::digest(body)),
        thumb: format!("{THUMB_PREFIX}thumbs/{id}.jpg"),
        min_version: None,
        kind,
    }
}

fn catalog_json(f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let t = item_for(Kind::Theme, "retro", "1.0.0", b"abc");
    let w = item_for(Kind::Widget, "clock", "2.0.0", b"abc");
    let mut v = serde_json::json!({
        "schema": 1,
        "future_field": [1, 2],
        "themes": [{
            "id": t.id, "name": t.name, "author": t.author, "version": t.version, "blurb": t.blurb,
            "file": t.file, "url": t.url, "size": t.size, "sha256": t.sha256, "thumb": t.thumb,
            "min_version": "0.8.0", "unknown": true
        }],
        "widgets": [{
            "id": w.id, "name": w.name, "author": w.author, "version": w.version, "blurb": w.blurb,
            "file": w.file, "url": w.url, "size": w.size, "sha256": w.sha256, "thumb": w.thumb
        }]
    });
    f(&mut v);
    serde_json::to_vec(&v).unwrap()
}

// ------------------------------------------------------------ catalog

#[test]
fn catalog_reads_a_good_file_and_ignores_unknown_fields() {
    let c = parse_catalog(&catalog_json(|_| {})).unwrap();
    assert_eq!((c.themes.len(), c.widgets.len()), (1, 1));
    assert_eq!(c.themes[0].kind, Kind::Theme);
    assert_eq!(c.widgets[0].kind, Kind::Widget);
    assert_eq!(c.find(Kind::Widget, "clock").unwrap().version, "2.0.0");
    assert!(c.find(Kind::Theme, "clock").is_none());
    // empty lists and missing blurb are fine
    let c = parse_catalog(br#"{"schema":1}"#).unwrap();
    assert!(c.themes.is_empty() && c.widgets.is_empty());
}

#[test]
fn catalog_refuses_bad_values() {
    let good_sha = "a".repeat(64);
    let cases: Vec<(&str, serde_json::Value)> = vec![
        ("id", "Retro".into()),
        ("id", "".into()),
        ("id", "a_b".into()),
        ("id", "x".repeat(65).into()),
        ("version", "1.0".into()),
        ("min_version", "x".into()),
        ("url", "https://evil.example/rwall/themes/rwall-theme-retro-1.0.0.zip".into()),
        ("url", "http://s3.lorsothy.app/rwall/themes/rwall-theme-retro-1.0.0.zip".into()),
        ("url", "https://s3.lorsothy.app/rwall/widgets/rwall-theme-retro-1.0.0.zip".into()),
        ("url", "https://s3.lorsothy.app.evil.example/rwall/themes/rwall-theme-retro-1.0.0.zip".into()),
        ("url", "https://s3.lorsothy.app/rwall/themes/../x.zip".into()),
        ("url", "https://s3.lorsothy.app/rwall/themes/rwall-theme-retro-1.0.0.zip?x=1".into()),
        ("url", "https://s3.lorsothy.app/rwall/themes/rwall-theme-retro-1.0.0.exe".into()),
        ("url", "https://s3.lorsothy.app/rwall/themes/%2e%2e/a.zip".into()),
        ("file", "other.zip".into()),
        ("thumb", "https://evil.example/t.jpg".into()),
        ("thumb", "https://rwall.lorsothy.app/t.jpg?x".into()),
        ("size", 0.into()),
        ("size", (64u64 * 1024 * 1024 + 1).into()),
        ("sha256", "abc".into()),
        ("sha256", good_sha.to_ascii_uppercase().into()),
        ("sha256", "z".repeat(64).into()),
        ("name", "".into()),
        ("author", "bad\u{7}".into()),
    ];
    for (key, value) in cases {
        let json = catalog_json(|v| v["themes"][0][key] = value.clone());
        assert!(parse_catalog(&json).is_err(), "{key} = {value} should be refused");
    }
    for key in ["id", "name", "author", "version", "file", "url", "size", "sha256", "thumb"] {
        let json = catalog_json(|v| {
            v["themes"][0].as_object_mut().unwrap().remove(key);
        });
        assert!(parse_catalog(&json).is_err(), "missing {key} should be refused");
    }
    assert!(parse_catalog(&catalog_json(|v| v["schema"] = 2.into())).is_err());
    assert!(parse_catalog(&catalog_json(|v| {
        let t = v["themes"][0].clone();
        v["themes"].as_array_mut().unwrap().push(t);
    }))
    .is_err());
    assert!(parse_catalog(&vec![b' '; 256 * 1024 + 1]).is_err());
    assert!(parse_catalog(b"not json").is_err());
    // a widget item with a theme url is refused too
    assert!(parse_catalog(&catalog_json(|v| v["widgets"][0]["url"] = v["themes"][0]["url"].clone())).is_err());
}

#[test]
fn installable_depends_on_min_version() {
    let mut i = item_for(Kind::Theme, "a", "1.0.0", b"x");
    assert!(is_installable(&i, "0.9.0"));
    i.min_version = Some("0.9.0".into());
    assert!(is_installable(&i, "0.9.0"));
    assert!(is_installable(&i, "0.10.0"));
    assert!(!is_installable(&i, "0.8.1"));
    i.min_version = Some("0.10.0".into());
    assert!(!is_installable(&i, "0.9.0"));
}

// ------------------------------------------------------------ links

#[test]
fn links_accept_only_the_two_forms() {
    let ok = |s: &str, k: Kind, id: &str| assert_eq!(parse_link(s), Some(Link { kind: k, id: id.into() }), "{s}");
    ok("rwall://add/theme/retro", Kind::Theme, "retro");
    ok("rwall://add/widget/clock-2/", Kind::Widget, "clock-2");
    ok("RWALL://add/theme/retro", Kind::Theme, "retro");
    ok("rwall://ADD/Widget/a", Kind::Widget, "a");
    for bad in [
        "",
        "rwall://",
        "rwall://add",
        "rwall://add/theme",
        "rwall://add/theme/",
        "rwall://add/theme//",
        "rwall://add/theme/retro//",
        "rwall://add/theme/retro?x=1",
        "rwall://add/theme/retro#top",
        "rwall://add/theme/retro/extra",
        "rwall://add/theme/re%74ro",
        "rwall://add/theme/Retro",
        "rwall://add/theme/re tro",
        "rwall://add/theme/..",
        "rwall://add/theme/a_b",
        "rwall://add/other/retro",
        "rwall://remove/theme/retro",
        "rwall:add/theme/retro",
        "rwall:/add/theme/retro",
        "http://add/theme/retro",
        " rwall://add/theme/retro",
        "rwall://add/theme/retro ",
        "rwall://add/theme/https://evil.example/x.zip",
        "rwall://ünï/theme/x",
    ] {
        assert_eq!(parse_link(bad), None, "{bad:?} should be refused");
    }
    assert_eq!(parse_link(&format!("rwall://add/theme/{}", "a".repeat(64))).map(|l| l.id.len()), Some(64));
    assert_eq!(parse_link(&format!("rwall://add/theme/{}", "a".repeat(65))), None);
    assert_eq!(parse_link(&format!("rwall://add/theme/{}", "a".repeat(500))), None);
}

// ------------------------------------------------------------ network

#[derive(Clone)]
struct Reply {
    status: u16,
    body: Vec<u8>,
    content_length: Option<usize>,
}

fn ok(body: &[u8]) -> Reply {
    Reply { status: 200, body: body.to_vec(), content_length: Some(body.len()) }
}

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
fn fetch_catalog_sends_nothing_about_the_user_and_checks_the_file() {
    let (base, seen) = serve(HashMap::from([
        ("/catalog.json", ok(&catalog_json(|_| {}))),
        ("/big.json", ok(&vec![b' '; 256 * 1024 + 10])),
        ("/redirect", Reply { status: 302, body: vec![], content_length: Some(0) }),
    ]));
    let c = fetch_catalog_from(&format!("{base}/catalog.json")).unwrap();
    assert_eq!(c.themes[0].id, "retro");
    let head = seen.lock().unwrap()[0].to_ascii_lowercase();
    assert!(head.starts_with("get /catalog.json http/1.1"), "{head}");
    assert!(head.contains("user-agent: rwall\r\n"), "{head}");
    assert!(!head.contains("cookie") && !head.contains(env!("CARGO_PKG_VERSION")), "{head}");
    assert!(fetch_catalog_from(&format!("{base}/big.json")).is_err());
    assert!(fetch_catalog_from(&format!("{base}/redirect")).is_err());
    assert!(fetch_catalog_from(&format!("{base}/missing.json")).is_err());
}

fn dl(url: &str, item: &Item, dir: &Path, cancel: &AtomicBool) -> (Result<PathBuf, String>, Vec<(u64, u64)>) {
    let mut calls = Vec::new();
    let r = download_from(url, item, dir, &mut |d, t| calls.push((d, t)), cancel);
    (r, calls)
}

fn leftovers(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()
}

#[test]
fn download_checks_size_and_hash_and_cleans_up() {
    let body: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let item = item_for(Kind::Theme, "retro", "1.0.0", &body);
    let mut short = body.clone();
    short.truncate(1000);
    let mut flipped = body.clone();
    flipped[500] ^= 1;
    let mut longer = body.clone();
    longer.extend_from_slice(b"extra");
    let (base, seen) = serve(HashMap::from([
        ("/good.zip", ok(&body)),
        ("/flipped.zip", ok(&flipped)),
        ("/short.zip", ok(&short)),
        // lies about nothing, but sends too much with no Content-Length check possible
        ("/longer.zip", Reply { status: 200, body: longer.clone(), content_length: None }),
        ("/wronglen.zip", Reply { status: 200, body: longer.clone(), content_length: Some(longer.len()) }),
        ("/cutoff.zip", Reply { status: 200, body: short.clone(), content_length: None }),
        ("/redirect.zip", Reply { status: 302, body: vec![], content_length: Some(0) }),
    ]));
    let never = AtomicBool::new(false);
    let dir = temp("download");

    let (r, calls) = dl(&format!("{base}/good.zip"), &item, &dir, &never);
    let path = r.unwrap();
    assert_eq!(path, dir.join("retro.zip"));
    assert_eq!(std::fs::read(&path).unwrap(), body);
    assert_eq!(calls.first(), Some(&(0, item.size)));
    assert_eq!(calls.last(), Some(&(item.size, item.size)));
    assert!(calls.windows(2).all(|w| w[0].0 <= w[1].0));
    assert_eq!(leftovers(&dir), vec!["retro.zip".to_string()]);
    let head = seen.lock().unwrap()[0].to_ascii_lowercase();
    assert!(head.contains("user-agent: rwall\r\n") && !head.contains("cookie") && !head.contains('?'), "{head}");

    // every failure: an error, no .part left, and the earlier good file is still there
    for route in ["flipped", "short", "longer", "wronglen", "cutoff", "redirect", "missing"] {
        let (r, _) = dl(&format!("{base}/{route}.zip"), &item, &dir, &never);
        assert!(r.is_err(), "{route} should fail");
        assert_eq!(leftovers(&dir), vec!["retro.zip".to_string()], "after {route}");
        assert_eq!(std::fs::read(&path).unwrap(), body, "after {route}");
    }

    // cancel: stops, leaves nothing
    let dir2 = temp("download-cancel");
    let cancel = AtomicBool::new(true);
    let (r, _) = dl(&format!("{base}/good.zip"), &item, &dir2, &cancel);
    assert_eq!(r.unwrap_err(), "cancelled");
    assert!(leftovers(&dir2).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&dir2);
}

#[test]
fn download_item_only_uses_allowed_hosts() {
    let mut item = item_for(Kind::Theme, "retro", "1.0.0", b"abc");
    let dir = temp("hosts");
    let never = AtomicBool::new(false);
    for url in [
        "http://127.0.0.1:1/rwall/themes/x.zip",
        "https://evil.example/rwall/themes/x.zip",
        "https://s3.lorsothy.app/rwall/widgets/x.zip",
        "https://s3.lorsothy.app@evil.example/rwall/themes/x.zip",
        "https://s3.lorsothy.app/rwall/themes/x.zip?a=b",
        "https://s3.lorsothy.app/rwall/themes/x.exe",
    ] {
        item.url = url.into();
        let r = download_item(&item, &dir, &mut |_, _| {}, &never);
        assert!(r.unwrap_err().contains("not an allowed"), "{url}");
    }
    assert!(leftovers(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------ theme packs

fn pack_at(dir: &Path, name: &str, entries: &[(&str, Vec<u8>)]) -> PathBuf {
    let p = dir.join(name);
    make_zip(&p, entries);
    p
}

fn err_of(entries: &[(&str, Vec<u8>)]) -> String {
    let dir = temp("err");
    let p = pack_at(&dir, "p.zip", entries);
    let e = validate_theme_pack(&p).expect_err("should be refused");
    let _ = std::fs::remove_dir_all(&dir);
    e
}

#[test]
fn good_pack_validates() {
    let dir = temp("good");
    let p = pack_at(&dir, "p.zip", &good_entries("retro"));
    let pack = validate_theme_pack(&p).unwrap();
    assert_eq!((pack.id.as_str(), pack.name.as_str(), pack.version.as_str()), ("retro", "Test retro", "1.0.0"));
    assert_eq!(pack.horizon, Some(40.0));
    let keys: Vec<_> = pack.pictures.iter().map(|p| p.key).collect();
    assert_eq!(keys, ["day", "dawn", "mask"]);
    assert_eq!((pack.pictures[0].width, pack.pictures[0].height), (32, 18));
    assert!(pack.warnings.is_empty(), "{:?}", pack.warnings);
    let item = item_for(Kind::Theme, "retro", "1.0.0", b"x");
    validate_theme_pack_for(&p, &item).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_day_is_needed_and_jpg_names_work() {
    let dir = temp("dayonly");
    let t = "format = 1\n[theme]\nid = \"a\"\nname = \"A\"\nauthor = \"x\"\nversion = \"0.1.0\"\n[scene]\nday = \"day.jpg\"\n";
    let mut jpg = Cursor::new(Vec::new());
    image::RgbImage::new(8, 8).write_to(&mut jpg, image::ImageFormat::Jpeg).unwrap();
    let p = pack_at(&dir, "p.zip", &[("theme.toml", t.as_bytes().to_vec()), ("day.jpg", jpg.into_inner())]);
    let pack = validate_theme_pack(&p).unwrap();
    assert_eq!(pack.pictures.len(), 1);
    assert_eq!(pack.horizon, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn warnings_do_not_refuse() {
    let dir = temp("warn");
    let mut e = good_entries("retro");
    e[0].1 = toml_for("retro", "1.0.0", "horizon = 120\npixel_rows = 10\n").into_bytes();
    e[2].1 = png(20, 18); // dawn: different size
    e[3].1 = png(10, 18); // mask: different shape
    let p = pack_at(&dir, "p.zip", &e);
    let pack = validate_theme_pack(&p).unwrap();
    assert_eq!(pack.warnings.len(), 4, "{:?}", pack.warnings);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pack_refuses_each_kind_of_bad_zip() {
    let g = || good_entries("retro");

    // missing day
    let mut e = g();
    e.retain(|(n, _)| *n != "day.png");
    assert!(err_of(&e).contains("day"), "missing day file");
    let mut e = g();
    e[0].1 = b"format = 1\n[theme]\nid = \"retro\"\nname = \"R\"\nauthor = \"x\"\nversion = \"1.0.0\"\n[scene]\ndawn = \"dawn.png\"\n".to_vec();
    assert!(err_of(&e).contains("day is missing"));

    // extra file
    let mut e = g();
    e.push(("readme.txt", b"hi".to_vec()));
    assert!(err_of(&e).contains("readme.txt"));
    // file the toml doesn't use
    let mut e = g();
    e.push(("night.png", png(32, 18)));
    assert!(err_of(&e).contains("night.png"));
    // both png and jpg of one picture
    let mut e = g();
    e.push(("day.jpg", png(32, 18)));
    assert!(err_of(&e).contains("day.jpg"));

    // folder entry
    let mut e = g();
    e.push(("sub/", vec![]));
    assert!(err_of(&e).contains("folder"));
    // file in a folder
    let mut e = g();
    e.push(("sub/day.png", png(8, 8)));
    assert!(err_of(&e).contains("folder"));

    // zip slip
    let mut e = g();
    e.push(("../evil.png", png(8, 8)));
    assert!(err_of(&e).contains("unsafe") || err_of(&e).contains("folder"));
    let mut e = g();
    e.push(("..\\evil.png", png(8, 8)));
    assert!(err_of(&e).contains("folder"));
    let mut e = g();
    e.push(("C:evil.png", png(8, 8)));
    assert!(err_of(&e).contains("unsafe"));

    // scene value with a path
    let mut e = g();
    e[0].1 = toml_for("retro", "1.0.0", "night = \"../day.png\"\n").into_bytes();
    assert!(err_of(&e).contains("night"));
    // scene value that names another picture's file
    let mut e = g();
    e[0].1 = toml_for("retro", "1.0.0", "night = \"dawn.png\"\n").into_bytes();
    assert!(err_of(&e).contains("night"));
    // scene value that names a file that isn't there
    let mut e = g();
    e[0].1 = toml_for("retro", "1.0.0", "night = \"night.png\"\n").into_bytes();
    assert!(err_of(&e).contains("not in the pack"));

    // bad toml and bad fields
    let mut e = g();
    e[0].1 = b"this is = = not toml".to_vec();
    assert!(err_of(&e).contains("theme.toml"));
    for (from, to) in [
        ("format = 1", "format = 2"),
        ("format = 1", "format = \"1\""),
        ("format = 1\n", ""),
        ("id = \"retro\"", "id = \"Retro\""),
        ("id = \"retro\"", "id = 5"),
        ("version = \"1.0.0\"", "version = \"1.0\""),
        ("author = \"Me\"", ""),
        ("name = \"Test retro\"", "name = \"\""),
        ("horizon = 40", "horizon = \"high\""),
        ("[scene]", "[scne]"),
    ] {
        let mut e = g();
        let t = String::from_utf8(e[0].1.clone()).unwrap().replace(from, to);
        assert_ne!(t.as_bytes(), &e[0].1[..], "{from}");
        e[0].1 = t.into_bytes();
        let _ = err_of(&e);
    }
    let mut e = g();
    e.remove(0);
    assert!(err_of(&e).contains("no theme.toml"));

    // pictures that don't decode
    let mut e = g();
    e[1].1 = b"not a png".to_vec();
    assert!(err_of(&e).contains("day.png"));
    let mut e = g();
    e[3].1 = png(16, 9)[..40].to_vec();
    assert!(err_of(&e).contains("mask.png"));

    // not a zip
    let dir = temp("notzip");
    let p = dir.join("p.zip");
    std::fs::write(&p, b"hello").unwrap();
    assert!(validate_theme_pack(&p).is_err());
    assert!(validate_theme_pack(&dir.join("missing.zip")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pack_refuses_size_limits() {
    // 17 entries
    let mut e = good_entries("retro");
    for n in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m"] {
        e.push((n, vec![]));
    }
    assert!(e.len() > 16);
    assert!(err_of(&e).contains("at most 16"));
    // exactly 16 distinct names would still be refused for unknown files, but not for count
    // one entry over 40 MB
    let mut e = good_entries("retro");
    e[1].1 = vec![0u8; 41 * 1024 * 1024];
    assert!(err_of(&e).contains("too big"));
    // total over 120 MB with every entry under 40 MB
    let toml = toml_for("retro", "1.0.0", "night = \"night.png\"\ndusk = \"dusk.png\"\n").into_bytes();
    let big = vec![0u8; 35 * 1024 * 1024];
    let e = vec![
        ("theme.toml", toml),
        ("day.png", big.clone()),
        ("dawn.png", big.clone()),
        ("dusk.png", big.clone()),
        ("night.png", big),
    ];
    assert!(err_of(&e).contains("120 MB"));
}

#[test]
fn catalog_and_pack_must_agree() {
    let dir = temp("agree");
    let p = pack_at(&dir, "p.zip", &good_entries("retro"));
    let wrong_id = item_for(Kind::Theme, "other", "1.0.0", b"x");
    assert!(validate_theme_pack_for(&p, &wrong_id).unwrap_err().contains("retro"));
    let wrong_version = item_for(Kind::Theme, "retro", "1.0.1", b"x");
    assert!(validate_theme_pack_for(&p, &wrong_version).unwrap_err().contains("version"));
    let widget = item_for(Kind::Widget, "retro", "1.0.0", b"x");
    assert!(validate_theme_pack_for(&p, &widget).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn install_unpacks_replaces_and_touches_nothing_else() {
    let cfg = temp("install");
    let dl = temp("install-dl");
    // things that must stay
    std::fs::write(cfg.join("wallpaper.toml"), "# mine\n").unwrap();
    std::fs::create_dir_all(cfg.join("themes").join("keepme")).unwrap();
    std::fs::write(cfg.join("themes").join("keepme").join("day.png"), b"x").unwrap();

    let p = pack_at(&dl, "p.zip", &good_entries("retro"));
    let pack = validate_theme_pack(&p).unwrap();
    let ins = install_theme_pack(&pack, &cfg).unwrap();
    let abs = std::path::absolute(&cfg).unwrap();
    assert_eq!(ins.dir, abs.join("themes").join("retro"));
    assert_eq!((ins.name.as_str(), ins.horizon, ins.replaced), ("Test retro", Some(40.0), false));
    let keys: Vec<_> = ins.files.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["day", "dawn", "mask"]);
    for (_, path) in &ins.files {
        assert!(path.is_absolute() && path.is_file(), "{}", path.display());
    }
    assert!(ins.dir.join("theme.toml").is_file());
    assert_eq!(installed_version(&cfg, "retro").as_deref(), Some("1.0.0"));
    assert_eq!(installed_version(&cfg, "nothing"), None);
    assert_eq!(installed_version(&cfg, "../x"), None);

    // a newer version replaces the old one; stale files from the old one are gone
    std::fs::write(ins.dir.join("stale.txt"), b"old").unwrap();
    let mut e = good_entries("retro");
    e[0].1 = toml_for("retro", "1.1.0", "horizon = 500\n").into_bytes();
    let p2 = pack_at(&dl, "p2.zip", &e);
    let ins2 = install_theme_pack(&validate_theme_pack(&p2).unwrap(), &cfg).unwrap();
    assert!(ins2.replaced);
    assert_eq!(ins2.horizon, Some(90.0), "horizon is clamped");
    assert!(!ins2.dir.join("stale.txt").exists());
    assert_eq!(installed_version(&cfg, "retro").as_deref(), Some("1.1.0"));

    // untouched
    assert_eq!(std::fs::read_to_string(cfg.join("wallpaper.toml")).unwrap(), "# mine\n");
    assert!(cfg.join("themes").join("keepme").join("day.png").is_file());
    // no temp folders left
    let mut names = leftovers(&cfg.join("themes"));
    names.sort();
    assert_eq!(names, ["keepme", "retro"]);

    // a failed install (zip changed after the check) leaves the old copy alone
    std::fs::copy(&p, &p2).unwrap(); // p2 now holds the 1.0.0 pack, but `pack2` expects 1.1.0
    let pack2 = validate_theme_pack(&p).unwrap();
    let mut tampered = pack2.clone();
    tampered.zip = dl.join("p3.zip");
    let mut e = good_entries("retro");
    e[1].1 = png(40, 40);
    make_zip(&tampered.zip, &e);
    assert!(install_theme_pack(&tampered, &cfg).unwrap_err().contains("changed"));
    assert_eq!(installed_version(&cfg, "retro").as_deref(), Some("1.1.0"));
    let mut names = leftovers(&cfg.join("themes"));
    names.sort();
    assert_eq!(names, ["keepme", "retro"]);
    let _ = std::fs::remove_dir_all(&cfg);
    let _ = std::fs::remove_dir_all(&dl);
}

// ------------------------------------------------------------ widget packs

const WIDGET_TOML: &[u8] = b"name = \"Clock\"\napi = 2\n";

fn widget_err_or_ok(file: &str, entries: &[(&str, Vec<u8>)], id: &str) -> Result<WidgetPackInfo, String> {
    let dir = temp("widget");
    let p = pack_at(&dir, file, entries);
    let item = item_for(Kind::Widget, id, "2.0.0", b"x");
    let r = verify_widget_pack(&p, &item);
    let _ = std::fs::remove_dir_all(&dir);
    r
}

#[test]
fn widget_pack_verify() {
    let wasm = ("widget.wasm", vec![0, 97, 115, 109]);
    let info = widget_err_or_ok("clock.zip", &[("widget.toml", WIDGET_TOML.to_vec()), wasm.clone()], "clock").unwrap();
    assert_eq!((info.name.as_str(), info.api, info.folder), ("Clock", 2, None));
    let info = widget_err_or_ok("whatever.zip", &[("clock/widget.toml", WIDGET_TOML.to_vec()), ("clock/widget.wasm", vec![1])], "clock").unwrap();
    assert_eq!(info.folder.as_deref(), Some("clock"));
    // wrong id
    assert!(widget_err_or_ok("other.zip", &[("widget.toml", WIDGET_TOML.to_vec())], "clock").is_err());
    assert!(widget_err_or_ok("x.zip", &[("other/widget.toml", WIDGET_TOML.to_vec())], "clock").is_err());
    // no widget.toml, two widgets, bad toml, zip slip, kind
    assert!(widget_err_or_ok("clock.zip", &[wasm.clone()], "clock").is_err());
    assert!(widget_err_or_ok("clock.zip", &[("a/widget.toml", WIDGET_TOML.to_vec()), ("b/widget.toml", WIDGET_TOML.to_vec())], "clock").is_err());
    assert!(widget_err_or_ok("clock.zip", &[("widget.toml", b"= =".to_vec())], "clock").is_err());
    assert!(widget_err_or_ok("clock.zip", &[("widget.toml", b"api = 2".to_vec())], "clock").is_err());
    assert!(widget_err_or_ok("clock.zip", &[("widget.toml", WIDGET_TOML.to_vec()), ("../evil", vec![1])], "clock").is_err());
    // names Windows treats as devices or streams, or can't hold
    for bad in ["CON", "nul.txt", "assets/com1.png", "lpt9", "a:b", "x.wasm:stream", "dot.", "space ", "q?.txt", "aux/x"] {
        let r = widget_err_or_ok("clock.zip", &[("widget.toml", WIDGET_TOML.to_vec()), (bad, vec![1])], "clock");
        assert!(r.is_err(), "{bad}");
    }
    let long = format!("{}.txt", "a".repeat(220));
    assert!(widget_err_or_ok("clock.zip", &[("widget.toml", WIDGET_TOML.to_vec()), (&long, vec![1])], "clock").is_err());
    // normal names still pass
    assert!(widget_err_or_ok("clock.zip", &[("widget.toml", WIDGET_TOML.to_vec()), ("assets/console.png", vec![1]), ("com10.txt", vec![1])], "clock").is_ok());
    let dir = temp("widget-kind");
    let p = pack_at(&dir, "clock.zip", &[("widget.toml", WIDGET_TOML.to_vec())]);
    assert!(verify_widget_pack(&p, &item_for(Kind::Theme, "clock", "1.0.0", b"x")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn download_name_matches_widget_importer_id_rule() {
    // download_item saves `<id>.zip`; with widget.toml at the root the importer names the
    // widget after the file stem, so the verify above and the importer agree.
    let item = item_for(Kind::Widget, "world-clock", "1.0.0", b"x");
    let stem = format!("{}.zip", item.id);
    assert_eq!(Path::new(&stem).file_stem().unwrap(), "world-clock");
}

// ------------------------------------------------------------ the real site output

fn site_catalog() -> Option<Vec<u8>> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/site/dist/client/catalog.json")).ok()
}

/// The catalog.json the site build wrote (when it was built) passes the app's parser.
#[test]
fn site_catalog_parses_when_built() {
    let Some(bytes) = site_catalog() else { return };
    let cat = parse_catalog(&bytes).unwrap();
    assert!(!cat.themes.is_empty());
}

/// The real packs pass the strict checks. Download the zips named in the site's catalog.json
/// into a folder, then: `RWALL_PACKS_DIR=<folder> cargo test -p rwall-packs -- --ignored real_packs`
#[test]
#[ignore]
fn real_packs_validate() {
    let dir = PathBuf::from(std::env::var("RWALL_PACKS_DIR").expect("set RWALL_PACKS_DIR"));
    let cat = parse_catalog(&site_catalog().expect("build the site first")).unwrap();
    let work = temp("real");
    for it in &cat.themes {
        let zip = dir.join(&it.file);
        assert_eq!(std::fs::metadata(&zip).unwrap().len(), it.size, "{}", it.id);
        assert_eq!(hex(&Sha256::digest(std::fs::read(&zip).unwrap())), it.sha256, "{}", it.id);
        let pack = validate_theme_pack_for(&zip, it).unwrap_or_else(|e| panic!("{}: {e}", it.id));
        let inst = install_theme_pack(&pack, &work).unwrap();
        assert!(inst.files.iter().all(|(_, p)| p.is_file()));
        println!("{} ok: {} pictures, warnings {:?}", it.id, pack.pictures.len(), pack.warnings);
    }
    for it in &cat.widgets {
        let zip = work.join(format!("{}.zip", it.id));
        std::fs::copy(dir.join(&it.file), &zip).unwrap();
        let info = verify_widget_pack(&zip, it).unwrap_or_else(|e| panic!("{}: {e}", it.id));
        assert!(info.api <= 3, "{}", it.id);
        println!("{} ok: {info:?}", it.id);
    }
    let _ = std::fs::remove_dir_all(&work);
}

// ------------------------------------------------------------ export

fn picture_file(dir: &Path, name: &str, format: image::ImageFormat) -> PathBuf {
    let img = image::RgbImage::from_fn(32, 18, |x, y| image::Rgb([(x * 7) as u8, (y * 5) as u8, 90]));
    let p = dir.join(name);
    img.save_with_format(&p, format).unwrap();
    p
}

#[test]
fn ids_from_scene_names() {
    assert_eq!(theme_id_from("Cozy Village 2"), "cozy-village-2");
    assert_eq!(theme_id_from("  Été / Nuit!! "), "t-nuit");
    assert_eq!(theme_id_from("***"), "my-theme");
    assert_eq!(theme_id_from(&"a".repeat(80)).len(), 64);
    assert!(valid_id(&theme_id_from("--Lake--")));
}

#[test]
fn an_exported_scene_is_a_valid_pack_that_installs() {
    let d = temp("export");
    let spec = ThemeExport {
        name: "My \"Lake\" scene".into(),
        author: "Me".into(),
        version: "1.0.0".into(),
        pictures: vec![
            ("day".into(), picture_file(&d, "a day.png", image::ImageFormat::Png)),
            ("night".into(), picture_file(&d, "n.jpg", image::ImageFormat::Jpeg)),
            ("dusk".into(), picture_file(&d, "dusk.webp", image::ImageFormat::WebP)),
            ("mask".into(), picture_file(&d, "m.bmp", image::ImageFormat::Bmp)),
        ],
        horizon: Some(120.0),
    };
    let out = d.join("rwall-theme-my-lake-scene-1.0.0.zip");
    let pack = export_theme_pack(&spec, &out).unwrap();
    assert_eq!(pack.id, "my-lake-scene");
    assert_eq!(pack.name, "My \"Lake\" scene");
    assert_eq!(pack.horizon, Some(90.0));
    let files: Vec<_> = pack.pictures.iter().map(|p| p.file.as_str()).collect();
    assert_eq!(files, ["day.png", "dusk.png", "night.jpg", "mask.png"]);
    assert!(!d.join("rwall-theme-my-lake-scene-1.0.0.zip.part").exists());

    let cfg = temp("export-cfg");
    let installed = install_theme_pack(&validate_theme_pack(&out).unwrap(), &cfg).unwrap();
    assert_eq!(installed.files.len(), 4);
    assert!(installed.dir.join("night.jpg").exists());
}

#[test]
fn export_refuses_a_scene_without_day_or_with_a_video() {
    let d = temp("export-bad");
    let night = picture_file(&d, "n.png", image::ImageFormat::Png);
    let mut spec = ThemeExport { name: "X".into(), author: "Me".into(), version: "1.0.0".into(), pictures: vec![("night".into(), night)], horizon: None };
    let out = d.join("x.zip");
    assert!(export_theme_pack(&spec, &out).unwrap_err().contains("no Day picture"));
    let clip = d.join("clip.mp4");
    std::fs::write(&clip, b"\0\0\0\x18ftypmp42 not really a video").unwrap();
    spec.pictures = vec![("day".into(), clip)];
    assert!(export_theme_pack(&spec, &out).unwrap_err().contains("video"));
    assert!(!out.exists());
}
