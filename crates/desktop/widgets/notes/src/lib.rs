//! rwall Notes widget: movable, resizable sticky notes with normal text and interactive todo lists.
//! Uses only the rwall widget interface (widgets/README.md, api 5).
//! No std: builds to a tiny standalone `widget.wasm`.
#![no_std]

#[link(wasm_import_module = "rwall")]
extern "C" {
    fn size(w: f32, h: f32);
    fn rect(x: f32, y: f32, w: f32, h: f32, radius: f32, rgba: u32);
    fn circle(cx: f32, cy: f32, r: f32, rgba: u32);
    fn line(x1: f32, y1: f32, x2: f32, y2: f32, width: f32, rgba: u32);
    fn text(ptr: *const u8, len: usize, x: f32, y: f32, px: f32, rgba: u32, align: i32, weight: i32);
    fn text_width(ptr: *const u8, len: usize, px: f32, weight: i32) -> f32;
    fn utc_ms() -> f64;
    fn setting(key: *const u8, len: usize, out: *mut u8, cap: usize) -> i32;
    fn bounds(out: *mut f32);
    fn store_read(out: *mut u8, cap: usize) -> i32;
    fn store_write(ptr: *const u8, len: usize) -> i32;
    fn edit_store() -> i32;
    fn spawn_copy() -> i32;
    fn close_self() -> i32;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

const MIN_W: f32 = 200.0;
const MIN_H: f32 = 140.0;
const MAX_W: f32 = 720.0;
const MAX_H: f32 = 840.0;
const DEFAULT_W: f32 = 300.0;
const DEFAULT_H: f32 = 270.0;

const HEADER_H: f32 = 36.0;
const PAD: f32 = 14.0;
const GRIP: f32 = 24.0;
const BTN_Y: f32 = 7.0;
const BTN_H: f32 = 22.0;
const DEL_W: f32 = 22.0;
const EDIT_W: f32 = 36.0;
const ADD_W: f32 = 22.0;

const WHITE: u32 = 0xFFFF_FFF2;
const DIM: u32 = 0xFFFF_FF9E;
const FAINT: u32 = 0xFFFF_FF6B;
const LINE_COL: u32 = 0xFFFF_FF1F;
const BTN_BG: u32 = 0xFFFF_FF1A;
const GRIP_COL: u32 = 0xFFFF_FF59;
const CHECK_DARK: u32 = 0x0F0F_14F2;
const BOX_BORDER: u32 = 0xFFFF_FF47;
const DONE_TEXT: u32 = 0xFFFF_FF70;
const DONE_STRIKE: u32 = 0xFFFF_FF5C;

struct Theme {
    id: &'static [u8],
    card: u32,
    header: u32,
    accent: u32,
    border: u32,
}

const THEMES: &[Theme] = &[
    Theme { id: b"amber", card: 0x211C_12C7, header: 0x382B_14B8, accent: 0xF5C4_54FF, border: 0xF5C4_5447 },
    Theme { id: b"slate", card: 0x1417_1FC7, header: 0x2429_36B8, accent: 0xA3BD_DBFF, border: 0xFFFF_FF29 },
    Theme { id: b"sage", card: 0x121F_1AC7, header: 0x1A33_26B8, accent: 0x6EE8_A1FF, border: 0x6EE8_A142 },
    Theme { id: b"sky", card: 0x121A_26C7, header: 0x1A29_40B8, accent: 0x61B8_FFFF, border: 0x61B8_FF42 },
    Theme { id: b"rose", card: 0x2414_1AC7, header: 0x3B1C_26B8, accent: 0xFA8C_A1FF, border: 0xFA8C_A142 },
    Theme { id: b"lavender", card: 0x1C17_26C7, header: 0x2E21_40B8, accent: 0xB894_F5FF, border: 0xB894_F542 },
];

fn pick_theme(name: &[u8]) -> &'static Theme {
    let mut i = 0;
    while i < THEMES.len() {
        if eq_ascii_icase(THEMES[i].id, name) {
            return &THEMES[i];
        }
        i += 1;
    }
    &THEMES[0]
}

fn eq_ascii_icase(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i].to_ascii_lowercase() != b[i].to_ascii_lowercase() {
            return false;
        }
        i += 1;
    }
    true
}

fn trim(mut s: &[u8]) -> &[u8] {
    while let [b' ' | b'\t' | b'\r' | b'\n', rest @ ..] = s {
        s = rest;
    }
    while let [rest @ .., b' ' | b'\t' | b'\r' | b'\n'] = s {
        s = rest;
    }
    s
}

fn starts_with(hay: &[u8], pat: &[u8]) -> bool {
    hay.len() >= pat.len() && &hay[..pat.len()] == pat
}

fn measure(s: &[u8], px: f32, weight: i32) -> f32 {
    if s.is_empty() {
        return 0.0;
    }
    unsafe { text_width(s.as_ptr(), s.len(), px, weight) }
}

fn draw_text(s: &[u8], x: f32, y: f32, px: f32, rgba: u32, align: i32, weight: i32) {
    if s.is_empty() {
        return;
    }
    unsafe { text(s.as_ptr(), s.len(), x, y, px, rgba, align, weight) }
}

fn draw_truncated(s: &[u8], x: f32, y: f32, px: f32, rgba: u32, weight: i32, max_w: f32) -> f32 {
    if s.is_empty() || max_w <= 6.0 {
        return x;
    }
    let full = measure(s, px, weight);
    if full <= max_w {
        draw_text(s, x, y, px, rgba, 0, weight);
        return x + full;
    }
    let ell = "...".as_bytes();
    let ell_w = measure(ell, px, weight);
    let mut end = s.len();
    while end > 0 {
        end -= 1;
        // Stay on UTF-8 char boundary
        while end > 0 && (s[end] & 0xC0) == 0x80 {
            end -= 1;
        }
        if measure(&s[..end], px, weight) + ell_w <= max_w {
            break;
        }
    }
    let mut buf = [0u8; 256];
    let n = end.min(buf.len() - 3);
    buf[..n].copy_from_slice(&s[..n]);
    buf[n..n + 3].copy_from_slice(ell);
    let w = measure(&buf[..n + 3], px, weight);
    draw_text(&buf[..n + 3], x, y, px, rgba, 0, weight);
    x + w
}

/// Small formatting buffer for numbers and status text.
struct SmallBuf {
    b: [u8; 96],
    n: usize,
}

impl SmallBuf {
    fn new() -> Self {
        Self { b: [0; 96], n: 0 }
    }
    fn push(&mut self, s: &[u8]) {
        for &c in s {
            if self.n < self.b.len() {
                self.b[self.n] = c;
                self.n += 1;
            }
        }
    }
    fn push_usize(&mut self, mut v: usize) {
        let mut d = [0u8; 12];
        let mut i = 0;
        loop {
            d[i] = b'0' + (v % 10) as u8;
            v /= 10;
            i += 1;
            if v == 0 {
                break;
            }
        }
        while i > 0 {
            i -= 1;
            self.push(&d[i..=i]);
        }
    }
    fn as_bytes(&self) -> &[u8] {
        &self.b[..self.n]
    }
}

const MAX_STORE: usize = 16384;
const MAX_TODOS: usize = 64;

#[derive(Clone, Copy)]
struct TodoHit {
    y: f32,
    h: f32,
    /// Byte index in `STORE` of the `' '` or `'x'` inside `- [ ] ` / `- [x] `
    mark_offset: usize,
}

struct State {
    w: f32,
    h: f32,
    has_size: bool,
    store: [u8; MAX_STORE],
    store_len: usize,
    todo_hits: [TodoHit; MAX_TODOS],
    todo_hit_count: usize,
    last_body_click: f64,
}

static mut STATE: State = State {
    w: DEFAULT_W,
    h: DEFAULT_H,
    has_size: false,
    store: [0; MAX_STORE],
    store_len: 0,
    todo_hits: [TodoHit { y: 0.0, h: 0.0, mark_offset: 0 }; MAX_TODOS],
    todo_hit_count: 0,
    last_body_click: 0.0,
};

fn state() -> &'static mut State {
    // WASM is strictly single-threaded
    unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
}

fn default_color_setting<'a>(out: &'a mut [u8; 24]) -> &'a [u8] {
    let key = b"color";
    let n = unsafe { setting(key.as_ptr(), key.len(), out.as_mut_ptr(), out.len()) };
    if n > 0 {
        let s = trim(&out[..(n as usize).min(out.len())]);
        if !s.is_empty() {
            return s;
        }
    }
    b"amber"
}

fn ensure_store(st: &mut State) {
    let n = unsafe { store_read(st.store.as_mut_ptr(), MAX_STORE) };
    if n > 0 {
        st.store_len = (n as usize).min(MAX_STORE);
        return;
    }
    // First run on a brand-new note: seed with a helpful starter note
    let mut cbuf = [0u8; 24];
    let col = default_color_setting(&mut cbuf);
    let mut pos = 0usize;
    let parts: [&[u8]; 4] = [
        b"title: Quick Notes\ncolor: ",
        col,
        b"\n---\nDrag the title bar to move me, or drag the bottom-right corner to resize.\n",
        b"- [ ] Click a checkbox to check it off\n- [ ] Click + to create a new note\n- [ ] Click Edit to write text & todos\n",
    ];
    for p in parts {
        let take = p.len().min(MAX_STORE - pos);
        st.store[pos..pos + take].copy_from_slice(&p[..take]);
        pos += take;
    }
    st.store_len = pos;
    unsafe {
        store_write(st.store.as_ptr(), st.store_len);
    }
}

fn sync_bounds(st: &mut State) {
    let mut b = [0.0f32; 2];
    unsafe { bounds(b.as_mut_ptr()) };
    if b[0] >= 1.0 && b[1] >= 1.0 {
        st.w = b[0].clamp(MIN_W, MAX_W);
        st.h = b[1].clamp(MIN_H, MAX_H);
        st.has_size = true;
    } else if !st.has_size {
        st.w = DEFAULT_W;
        st.h = DEFAULT_H;
        st.has_size = true;
    }
}

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    let mut i = 0;
    while i + needle.len() <= hay.len() {
        if &hay[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Draw one wrapped paragraph line by line; returns (new_y, overflow_lines).
fn draw_wrapped_paragraph(
    para: &[u8],
    x: f32,
    mut y: f32,
    max_w: f32,
    bottom_limit: f32,
    px: f32,
    line_h: f32,
) -> (f32, usize) {
    let mut overflow = 0usize;
    if para.is_empty() {
        if y + line_h <= bottom_limit {
            y += line_h;
        } else {
            overflow += 1;
        }
        return (y, overflow);
    }
    let mut pos = 0usize;
    while pos < para.len() {
        // Skip leading spaces on wrapped continuation lines
        while pos < para.len() && para[pos] == b' ' {
            pos += 1;
        }
        if pos >= para.len() {
            break;
        }
        let rest = &para[pos..];
        let mut take = rest.len();
        if measure(rest, px, 0) > max_w {
            // Find the longest prefix that fits
            let mut fit = 0usize;
            let mut last_space = 0usize;
            let mut i = 0usize;
            while i < rest.len() {
                // Advance one UTF-8 character
                let mut next = i + 1;
                while next < rest.len() && (rest[next] & 0xC0) == 0x80 {
                    next += 1;
                }
                if measure(&rest[..next], px, 0) <= max_w {
                    fit = next;
                    if rest[i] == b' ' {
                        last_space = i;
                    }
                    i = next;
                } else {
                    break;
                }
            }
            if last_space > 0 {
                take = last_space;
            } else if fit > 0 {
                take = fit;
            } else {
                // At least one char so we always make progress
                let mut next = 1;
                while next < rest.len() && (rest[next] & 0xC0) == 0x80 {
                    next += 1;
                }
                take = next;
            }
        }
        if y + line_h <= bottom_limit {
            draw_text(&rest[..take], x, y + 12.5, px, WHITE, 0, 0);
            y += line_h;
        } else {
            overflow += 1;
        }
        pos += take;
    }
    (y, overflow)
}

fn button_rects(w: f32) -> (f32, f32, f32) {
    let del_x = w - PAD - DEL_W;
    let edit_x = del_x - 5.0 - EDIT_W;
    let add_x = edit_x - 5.0 - ADD_W;
    (add_x, edit_x, del_x)
}

fn in_rect(x: f32, y: f32, rx: f32, ry: f32, rw: f32, rh: f32) -> bool {
    x >= rx && x < rx + rw && y >= ry && y < ry + rh
}

#[no_mangle]
pub extern "C" fn resize(w: f32, h: f32) {
    let st = state();
    st.w = w.clamp(MIN_W, MAX_W);
    st.h = h.clamp(MIN_H, MAX_H);
    st.has_size = true;
}

#[no_mangle]
pub extern "C" fn draw() -> i32 {
    let st = state();
    sync_bounds(st);
    ensure_store(st);

    let (w, h) = (st.w, st.h);
    let raw = &st.store[..st.store_len];

    // Parse header (`title:`, `color:`) before `\n---\n`
    let mut title: &[u8] = b"Note";
    let mut cbuf = [0u8; 24];
    let mut color_name: &[u8] = default_color_setting(&mut cbuf);
    let body_start = if let Some(sep) = find_subslice(raw, b"\n---\n") {
        let head = &raw[..sep];
        for line in head.split(|&c| c == b'\n') {
            let l = trim(line);
            if starts_with(l, b"title:") {
                let v = trim(&l[6..]);
                if !v.is_empty() {
                    title = v;
                }
            } else if starts_with(l, b"color:") {
                let v = trim(&l[6..]);
                if !v.is_empty() {
                    color_name = v;
                }
            }
        }
        sep + 5
    } else if starts_with(raw, b"---\n") {
        4
    } else {
        0
    };

    let th = pick_theme(color_name);
    let radius = 14.0;

    unsafe {
        size(w, h);
        // Subtle outer border + card background
        rect(0.0, 0.0, w, h, radius, th.border);
        rect(1.0, 1.0, w - 2.0, h - 2.0, radius - 1.0, th.card);

        // Header band (single non-overlapping rounded bar so alpha never double-blends)
        rect(4.0, 4.0, w - 8.0, HEADER_H - 4.0, 10.0, th.header);
        rect(1.0, HEADER_H + 3.0, w - 2.0, 1.0, 0.0, LINE_COL);

        // Accent dot
        circle(PAD + 4.0, HEADER_H / 2.0 + 0.5, 4.5, th.accent);

        // Header buttons: [+] [Edit] [x]
        let (add_x, edit_x, del_x) = button_rects(w);
        rect(add_x, BTN_Y, ADD_W, BTN_H, 6.0, BTN_BG);
        draw_text(b"+", add_x + ADD_W / 2.0, BTN_Y + 16.0, 14.0, WHITE, 1, 1);

        rect(edit_x, BTN_Y, EDIT_W, BTN_H, 6.0, BTN_BG);
        draw_text(b"Edit", edit_x + EDIT_W / 2.0, BTN_Y + 15.0, 11.0, WHITE, 1, 1);

        rect(del_x, BTN_Y, DEL_W, BTN_H, 6.0, BTN_BG);
        draw_text("\u{00D7}".as_bytes(), del_x + DEL_W / 2.0, BTN_Y + 16.0, 14.0, DIM, 1, 1);

        // Title
        let title_x = PAD + 15.0;
        let title_max_w = (add_x - title_x - 8.0).max(20.0);
        draw_truncated(title, title_x, 23.0, 13.5, WHITE, 1, title_max_w);

        // Bottom-right resize grip
        line(w - 13.0, h - 5.0, w - 5.0, h - 13.0, 1.4, GRIP_COL);
        line(w - 8.5, h - 5.0, w - 5.0, h - 8.5, 1.4, GRIP_COL);
    }

    // Scan body lines once to count normal text & todos
    let body = &raw[body_start..];
    let mut has_text = false;
    let mut todo_total = 0usize;
    let mut todo_done = 0usize;
    for line in body.split(|&c| c == b'\n') {
        let l = if line.ends_with(b"\r") { &line[..line.len() - 1] } else { line };
        if starts_with(l, b"- [ ] ") {
            todo_total += 1;
        } else if starts_with(l, b"- [x] ") || starts_with(l, b"- [X] ") {
            todo_total += 1;
            todo_done += 1;
        } else if !trim(l).is_empty() {
            has_text = true;
        }
    }

    let content_x = PAD;
    let content_w = (w - 2.0 * PAD).max(40.0);
    let bottom_limit = h - 22.0;
    let mut y = HEADER_H + 14.0;
    let mut overflow = 0usize;
    st.todo_hit_count = 0;

    if !has_text && todo_total == 0 {
        draw_text(b"Click Edit to add text or todos...", content_x, y + 12.0, 12.5, DIM, 0, 0);
    }

    // Pass 1: normal text lines
    if has_text {
        let mut last_nonempty = 0usize;
        let mut line_idx = 0usize;
        for line in body.split(|&c| c == b'\n') {
            let l = if line.ends_with(b"\r") { &line[..line.len() - 1] } else { line };
            if !(starts_with(l, b"- [ ] ") || starts_with(l, b"- [x] ") || starts_with(l, b"- [X] ")) && !trim(l).is_empty() {
                last_nonempty = line_idx + 1;
            }
            line_idx += 1;
        }
        let mut idx = 0usize;
        for line in body.split(|&c| c == b'\n') {
            if idx >= last_nonempty {
                break;
            }
            let l = if line.ends_with(b"\r") { &line[..line.len() - 1] } else { line };
            if !(starts_with(l, b"- [ ] ") || starts_with(l, b"- [x] ") || starts_with(l, b"- [X] ")) {
                let (ny, ov) = draw_wrapped_paragraph(l, content_x, y, content_w, bottom_limit, 13.0, 18.0);
                y = ny;
                overflow += ov;
            }
            idx += 1;
        }
    }

    // Divider between normal text and todo list
    if has_text && todo_total > 0 && y + 14.0 < bottom_limit {
        y += 5.0;
        unsafe { rect(content_x, y, content_w, 1.0, 0.0, LINE_COL) };
        y += 9.0;
    }

    // Pass 2: todo list rows (recording exact byte offset of the check character in `STORE`)
    if todo_total > 0 {
        let px = 12.5;
        let box_sz = 14.0;
        let text_x = content_x + box_sz + 8.0;
        let text_w = (content_w - box_sz - 8.0).max(20.0);
        let row_h = 22.0;

        let mut offset = body_start;
        for row in body.split(|&c| c == b'\n') {
            let line_len = row.len();
            let l = if row.ends_with(b"\r") { &row[..row.len() - 1] } else { row };
            let is_open = starts_with(l, b"- [ ] ");
            let is_done = starts_with(l, b"- [x] ") || starts_with(l, b"- [X] ");
            if is_open || is_done {
                if y + row_h > bottom_limit {
                    overflow += 1;
                } else {
                    let by = y + (row_h - box_sz) / 2.0 - 1.0;
                    unsafe {
                        if is_done {
                            rect(content_x, by, box_sz, box_sz, 4.0, th.accent);
                            line(content_x + 3.2, by + 7.2, content_x + 6.0, by + 10.2, 1.8, CHECK_DARK);
                            line(content_x + 6.0, by + 10.2, content_x + 11.0, by + 4.2, 1.8, CHECK_DARK);
                        } else {
                            rect(content_x, by, box_sz, box_sz, 4.0, BOX_BORDER);
                            rect(content_x + 1.4, by + 1.4, box_sz - 2.8, box_sz - 2.8, 2.8, th.card);
                        }
                    }
                    let label = &l[6..];
                    let col = if is_done { DONE_TEXT } else { WHITE };
                    let base_y = y + 14.5;
                    let end_x = draw_truncated(label, text_x, base_y, px, col, 0, text_w);
                    if is_done && end_x > text_x {
                        unsafe { line(text_x, base_y - 4.0, end_x, base_y - 4.0, 1.1, DONE_STRIKE) };
                    }
                    if st.todo_hit_count < MAX_TODOS {
                        st.todo_hits[st.todo_hit_count] = TodoHit { y, h: row_h, mark_offset: offset + 3 };
                        st.todo_hit_count += 1;
                    }
                    y += row_h;
                }
            }
            offset += line_len + 1;
        }
    }

    // Footer status
    if overflow > 0 {
        let mut msg = SmallBuf::new();
        msg.push(b"+");
        msg.push_usize(overflow);
        msg.push(" more \u{2014} drag corner to resize".as_bytes());
        draw_truncated(msg.as_bytes(), content_x, h - 7.0, 10.5, DIM, 0, content_w - 20.0);
    } else if todo_total > 0 {
        let mut msg = SmallBuf::new();
        msg.push_usize(todo_done);
        msg.push(b"/");
        msg.push_usize(todo_total);
        msg.push(b" done");
        draw_text(msg.as_bytes(), content_x, h - 7.0, 10.5, FAINT, 0, 0);
    }

    0 // only redraw after clicks, resizes, or store edits
}

#[no_mangle]
pub extern "C" fn hit(x: f32, y: f32) -> i32 {
    let st = state();
    let (w, h) = (st.w, st.h);
    let (add_x, edit_x, del_x) = button_rects(w);
    if in_rect(x, y, add_x, BTN_Y, ADD_W, BTN_H)
        || in_rect(x, y, edit_x, BTN_Y, EDIT_W, BTN_H)
        || in_rect(x, y, del_x, BTN_Y, DEL_W, BTN_H)
    {
        return 2; // Click
    }
    if y <= HEADER_H + 1.0 {
        return 1; // Drag to move
    }
    if x >= w - GRIP && y >= h - GRIP {
        return 3; // Resize
    }
    2 // Click (todo row toggle or double-click body to edit)
}

#[no_mangle]
pub extern "C" fn click(x: f32, y: f32) {
    let st = state();
    let (add_x, edit_x, del_x) = button_rects(st.w);
    if in_rect(x, y, add_x, BTN_Y, ADD_W, BTN_H) {
        unsafe { spawn_copy() };
        return;
    }
    if in_rect(x, y, edit_x, BTN_Y, EDIT_W, BTN_H) {
        unsafe { edit_store() };
        return;
    }
    if in_rect(x, y, del_x, BTN_Y, DEL_W, BTN_H) {
        unsafe { close_self() };
        return;
    }
    // Check todo rows
    let mut i = 0;
    while i < st.todo_hit_count {
        let hit = st.todo_hits[i];
        if y >= hit.y && y < hit.y + hit.h && x >= PAD - 2.0 && x < st.w - PAD + 2.0 {
            if hit.mark_offset < st.store_len {
                let cur = st.store[hit.mark_offset];
                st.store[hit.mark_offset] = if cur == b' ' { b'x' } else { b' ' };
                unsafe { store_write(st.store.as_ptr(), st.store_len) };
            }
            return;
        }
        i += 1;
    }
    // Double-click body opens the editor
    let now = unsafe { utc_ms() };
    if now - st.last_body_click > 0.0 && now - st.last_body_click < 450.0 {
        st.last_body_click = 0.0;
        unsafe { edit_store() };
    } else {
        st.last_body_click = now;
    }
}
