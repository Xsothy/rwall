//! rwall clock widget: the time from the internet-synced clock, the date, and any number of
//! other time zones under it. Uses only the rwall widget interface (widgets/README.md, api 2).
//! No std: the module is a few KB and needs nothing but what rwall provides.
//!
//! Settings (Settings -> Widgets, or `[widgets.clock]` in wallpaper.toml):
//!   zones   = "Asia/Tokyo, Europe/London=London office"   other zones, `name=label` optional
//!   home    = ""        the big time's zone; empty = Windows' zone
//!   h24     = true      24-hour time
//!   seconds = true      show seconds
#![no_std]

#[link(wasm_import_module = "rwall")]
extern "C" {
    fn size(w: f32, h: f32);
    fn rect(x: f32, y: f32, w: f32, h: f32, radius: f32, rgba: u32);
    fn circle(cx: f32, cy: f32, r: f32, rgba: u32);
    fn line(x1: f32, y1: f32, x2: f32, y2: f32, width: f32, rgba: u32);
    fn text(ptr: *const u8, len: usize, x: f32, y: f32, px: f32, rgba: u32, align: i32, weight: i32);
    fn text_width(ptr: *const u8, len: usize, px: f32, weight: i32) -> f32;
    fn time(out: *mut i32);
    fn zone(name: *const u8, len: usize, out: *mut i32) -> i32;
    fn sync(out: *mut i32);
    fn setting(key: *const u8, len: usize, out: *mut u8, cap: usize) -> i32;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

const W: f32 = 280.0;
const ROW: f32 = 32.0;
const MAX_ZONES: usize = 10;
const CARD: u32 = 0x0000_0066; // black, 40 %
const WHITE: u32 = 0xFFFF_FFF2;
const DIM: u32 = 0xFFFF_FF9E;
const FAINT: u32 = 0xFFFF_FF66;
const TRACK: u32 = 0xFFFF_FF1F;
const WARM: u32 = 0xFFDB_80FF;
const GOOD: u32 = 0x6EE7_A0FF;
const BAD: u32 = 0xFF8A_6EFF;

const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const SHORT_DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

/// A small text buffer (no allocator here).
struct Buf {
    b: [u8; 96],
    n: usize,
}

impl Buf {
    fn new() -> Self {
        Self { b: [0; 96], n: 0 }
    }
    fn s(mut self, s: &str) -> Self {
        for &c in s.as_bytes() {
            if self.n < self.b.len() {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
        self
    }
    fn bytes(self, s: &[u8]) -> Self {
        self.s(core::str::from_utf8(s).unwrap_or("?"))
    }
    fn num(self, v: i32) -> Self {
        let mut digits = [0u8; 10];
        let (mut v, mut i) = (v.unsigned_abs(), 0);
        loop {
            digits[i] = b'0' + (v % 10) as u8;
            v /= 10;
            i += 1;
            if v == 0 {
                break;
            }
        }
        let mut out = self;
        while i > 0 {
            i -= 1;
            out = out.bytes(&digits[i..=i]);
        }
        out
    }
    fn two(self, v: i32) -> Self {
        if v < 10 { self.s("0").num(v) } else { self.num(v) }
    }
    fn draw(&self, x: f32, y: f32, px: f32, rgba: u32, align: i32, weight: i32) {
        unsafe { text(self.b.as_ptr(), self.n, x, y, px, rgba, align, weight) }
    }
    fn width(&self, px: f32, weight: i32) -> f32 {
        unsafe { text_width(self.b.as_ptr(), self.n, px, weight) }
    }
}

/// A setting's text into `out`; None when it isn't set.
fn get<'a>(key: &str, out: &'a mut [u8]) -> Option<&'a [u8]> {
    let n = unsafe { setting(key.as_ptr(), key.len(), out.as_mut_ptr(), out.len()) };
    (n >= 0).then(|| &out[..(n as usize).min(out.len())])
}

fn flag(key: &str, default: bool) -> bool {
    let mut b = [0u8; 8];
    match get(key, &mut b) {
        Some(b"true") => true,
        Some(b"false") => false,
        _ => default,
    }
}

fn trim(mut s: &[u8]) -> &[u8] {
    while let [b' ' | b'\t', rest @ ..] = s {
        s = rest;
    }
    while let [rest @ .., b' ' | b'\t'] = s {
        s = rest;
    }
    s
}

/// Fields of a zone: year, month, day, hour, minute, second, ms, weekday, utc offset (min).
type T = [i32; 9];

/// Time in zone `name` (empty = Windows' zone). None while rwall is still asking for it.
fn zone_time(name: &[u8]) -> Option<T> {
    let mut t = [0i32; 9];
    (unsafe { zone(name.as_ptr(), name.len(), t.as_mut_ptr()) } == 1).then_some(t)
}

/// "14:05" or "2:05" (+ "PM" returned separately)
fn hhmm(t: &T, h24: bool) -> (Buf, &'static str) {
    if h24 {
        (Buf::new().two(t[3]).s(":").two(t[4]), "")
    } else {
        let h = if t[3] % 12 == 0 { 12 } else { t[3] % 12 };
        (Buf::new().num(h).s(":").two(t[4]), if t[3] < 12 { "AM" } else { "PM" })
    }
}

fn day_number(t: &T) -> i32 {
    t[0] * 400 + t[1] * 32 + t[2] // only compared, so any increasing number works
}

/// "+2h", "-3h30", "same time"
fn diff(b: Buf, minutes: i32) -> Buf {
    if minutes == 0 {
        return b.s("same time");
    }
    let b = b.s(if minutes > 0 { "+" } else { "\u{2212}" }).num(minutes.abs() / 60).s("h");
    if minutes.abs() % 60 != 0 { b.two(minutes.abs() % 60) } else { b }
}

/// The zone list: (name, label) pairs from "A/B, C/D=Label".
fn zones<'a>(list: &'a [u8], out: &mut [(&'a [u8], &'a [u8]); MAX_ZONES]) -> usize {
    let mut n = 0;
    for part in list.split(|&c| c == b',' || c == b';' || c == b'\n') {
        let part = trim(part);
        if part.is_empty() || n == MAX_ZONES {
            continue;
        }
        let (name, label) = match part.iter().position(|&c| c == b'=') {
            Some(i) => (trim(&part[..i]), trim(&part[i + 1..])),
            None => (part, &part[part.iter().rposition(|&c| c == b'/').map_or(0, |i| i + 1)..]),
        };
        out[n] = (name, label);
        n += 1;
    }
    n
}

/// Underscores in IANA city names read as spaces.
fn label_buf(label: &[u8]) -> Buf {
    let mut b = Buf::new();
    for &c in label {
        b = b.bytes(&[if c == b'_' { b' ' } else { c }]);
    }
    b
}

#[no_mangle]
pub extern "C" fn draw() -> i32 {
    let h24 = flag("h24", true);
    let show_secs = flag("seconds", true);
    let mut home_buf = [0u8; 64];
    let home = get("home", &mut home_buf).map(trim).unwrap_or(b"");
    let mut list_buf = [0u8; 1024];
    let list = get("zones", &mut list_buf).unwrap_or(b"");
    let mut zl: [(&[u8], &[u8]); MAX_ZONES] = [(b"", b""); MAX_ZONES];
    let nz = zones(list, &mut zl);

    let mut st = [0i32; 3];
    unsafe { sync(st.as_mut_ptr()) };
    let [state, offset_ms, _age] = st;
    let clock_off = state != 0 && offset_ms.abs() >= 2000;

    // the main time: the chosen zone, else Windows' zone (also while the zone is loading)
    let now = zone_time(home).unwrap_or_else(|| {
        let mut t = [0i32; 9];
        unsafe { time(t.as_mut_ptr()) };
        t
    });
    let head = if clock_off { 134.0 } else { 116.0 };
    let h = head + if nz > 0 { 6.0 + ROW * nz as f32 } else { 0.0 };
    unsafe {
        size(W, h);
        rect(0.0, 0.0, W, h, 22.0, CARD);
    }

    // 14:05 big, :07 (or PM) small next to it
    let (hm, ampm) = hhmm(&now, h24);
    hm.draw(22.0, 68.0, 56.0, WHITE, 0, 1);
    let mut x = 22.0 + hm.width(56.0, 1) + 6.0;
    if show_secs {
        let s = Buf::new().two(now[5]);
        s.draw(x, 68.0, 22.0, DIM, 0, 0);
        x += s.width(22.0, 0) + 6.0;
    }
    if !ampm.is_empty() {
        Buf::new().s(ampm).draw(x, 68.0, 15.0, DIM, 0, 1);
    }

    // sync dot, top right: green = internet time, orange = last check failed, grey = PC clock
    let dot = match state {
        1 => GOOD,
        2 => WARM,
        _ => FAINT,
    };
    unsafe { circle(W - 22.0, 22.0, 4.0, dot) };

    // Friday, 13 November (and the home zone's name when it isn't Windows' own)
    let mut date = Buf::new()
        .s(DAYS[(now[7] as usize).min(6)])
        .s(", ")
        .num(now[2])
        .s(" ")
        .s(MONTHS[((now[1] - 1).max(0) as usize).min(11)]);
    if !home.is_empty() {
        let city = &home[home.iter().rposition(|&c| c == b'/').map_or(0, |i| i + 1)..];
        date = date.s(" \u{00B7} ");
        for &c in city {
            date = date.bytes(&[if c == b'_' { b' ' } else { c }]);
        }
    }
    date.draw(24.0, 94.0, 15.0, DIM, 0, 0);

    // the minute filling up along the bottom of the header
    let (x0, x1, y) = (24.0, W - 24.0, 104.0);
    let k = (now[5] as f32 + now[6] as f32 / 1000.0) / 60.0;
    unsafe {
        line(x0, y, x1, y, 2.0, TRACK);
        line(x0, y, x0 + (x1 - x0) * k, y, 2.0, WARM);
    }

    // the PC's own clock is off: say by how much (the shown time is already correct)
    if clock_off {
        let a = offset_ms.unsigned_abs() / 1000;
        let mut b = Buf::new().s("PC clock is ");
        b = if a >= 3600 { b.num((a / 3600) as i32).s("h ").num((a / 60 % 60) as i32).s("m") }
            else if a >= 60 { b.num((a / 60) as i32).s("m ").num((a % 60) as i32).s("s") }
            else { b.num(a as i32).s("s") };
        b.s(if offset_ms > 0 { " slow \u{00B7} fixed here" } else { " fast \u{00B7} fixed here" })
            .draw(24.0, 124.0, 12.0, BAD, 0, 0);
    }

    // other zones: label, difference / day, time
    let mut pending = zone_time(home).is_none() && !home.is_empty();
    let mut y = head + 6.0;
    for &(name, label) in zl.iter().take(nz) {
        unsafe { line(24.0, y, W - 24.0, y, 1.0, TRACK) };
        let base = y + 21.0;
        let lbl = label_buf(label);
        lbl.draw(24.0, base, 14.0, WHITE, 0, 0);
        let lx = 24.0 + lbl.width(14.0, 0) + 8.0;
        match zone_time(name) {
            Some(t) => {
                let dn = day_number(&t) - day_number(&now);
                let mut note = diff(Buf::new(), t[8] - now[8]);
                if dn != 0 {
                    note = note.s(" \u{00B7} ").s(SHORT_DAYS[(t[7] as usize).min(6)]);
                }
                note.draw(lx, base, 11.0, DIM, 0, 0);
                let (zt, zap) = hhmm(&t, h24);
                let right = W - 24.0;
                if zap.is_empty() {
                    zt.draw(right, base, 17.0, WHITE, 2, 1);
                } else {
                    let ap = Buf::new().s(zap);
                    ap.draw(right, base, 11.0, DIM, 2, 1);
                    zt.draw(right - ap.width(11.0, 1) - 4.0, base, 17.0, WHITE, 2, 1);
                }
            }
            None => {
                pending = true;
                Buf::new().s("loading\u{2026}").draw(W - 24.0, base, 12.0, FAINT, 2, 0);
            }
        }
        y += ROW;
    }

    // again at the next second (or the next minute without seconds)
    let ms = 1000 - now[6].clamp(0, 999);
    if show_secs || pending { ms } else { ms + (59 - now[5].clamp(0, 59)) * 1000 }
}

/// Drag it from anywhere on the card.
#[no_mangle]
pub extern "C" fn hit(_x: f32, _y: f32) -> i32 {
    1
}
