//! Sticky notes on the desktop: movable, resizable cards that hold normal text and a todo list.
//! Stored in `notes.json` next to `wallpaper.toml`. Drawn on the CPU into premultiplied RGBA
//! images only when a note changes, then pasted on the wallpaper by the GPU.
use crate::widget::{Canvas, Face, Fonts, Rgba, DIM, LINE, WHITE};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MIN_W: f32 = 200.0;
pub const MIN_H: f32 = 140.0;
pub const MAX_W: f32 = 720.0;
pub const MAX_H: f32 = 840.0;
pub const DEFAULT_W: f32 = 280.0;
pub const DEFAULT_H: f32 = 260.0;

pub struct Theme {
    pub id: &'static str,
    pub label: &'static str,
    pub card: Rgba,
    pub header: Rgba,
    pub accent: Rgba,
    pub border: Rgba,
}

pub const THEMES: &[Theme] = &[
    Theme {
        id: "amber",
        label: "Amber",
        card: [0.13, 0.11, 0.07, 0.78],
        header: [0.22, 0.17, 0.08, 0.72],
        accent: [0.96, 0.77, 0.33, 1.0],
        border: [0.96, 0.77, 0.33, 0.28],
    },
    Theme {
        id: "slate",
        label: "Slate",
        card: [0.08, 0.09, 0.12, 0.78],
        header: [0.14, 0.16, 0.21, 0.72],
        accent: [0.64, 0.74, 0.86, 1.0],
        border: [1.0, 1.0, 1.0, 0.16],
    },
    Theme {
        id: "sage",
        label: "Sage",
        card: [0.07, 0.12, 0.10, 0.78],
        header: [0.10, 0.20, 0.15, 0.72],
        accent: [0.43, 0.91, 0.63, 1.0],
        border: [0.43, 0.91, 0.63, 0.26],
    },
    Theme {
        id: "sky",
        label: "Sky",
        card: [0.07, 0.10, 0.15, 0.78],
        header: [0.10, 0.16, 0.25, 0.72],
        accent: [0.38, 0.72, 1.0, 1.0],
        border: [0.38, 0.72, 1.0, 0.26],
    },
    Theme {
        id: "rose",
        label: "Rose",
        card: [0.14, 0.08, 0.10, 0.78],
        header: [0.23, 0.11, 0.15, 0.72],
        accent: [0.98, 0.55, 0.63, 1.0],
        border: [0.98, 0.55, 0.63, 0.26],
    },
    Theme {
        id: "lavender",
        label: "Lavender",
        card: [0.11, 0.09, 0.15, 0.78],
        header: [0.18, 0.13, 0.25, 0.72],
        accent: [0.72, 0.58, 0.96, 1.0],
        border: [0.72, 0.58, 0.96, 0.26],
    },
];

pub fn theme(id: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

fn default_color() -> String {
    "amber".into()
}

fn default_w() -> f32 {
    DEFAULT_W
}

fn default_h() -> f32 {
    DEFAULT_H
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TodoItem {
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub todos: Vec<TodoItem>,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default = "default_w")]
    pub w: f32,
    #[serde(default = "default_h")]
    pub h: f32,
    #[serde(default = "default_color")]
    pub color: String,
}

impl Note {
    pub fn clamp_size(&mut self) {
        self.w = if self.w.is_finite() { self.w.clamp(MIN_W, MAX_W) } else { DEFAULT_W };
        self.h = if self.h.is_finite() { self.h.clamp(MIN_H, MAX_H) } else { DEFAULT_H };
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct NotesFile {
    #[serde(default = "one")]
    pub next_id: u64,
    #[serde(default)]
    pub notes: Vec<Note>,
}

fn one() -> u64 {
    1
}

impl NotesFile {
    pub fn add_note(&mut self, x: f32, y: f32) -> &mut Note {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        let color = THEMES[(id as usize - 1) % THEMES.len()].id.to_string();
        self.notes.push(Note {
            id,
            title: "Note".into(),
            text: String::new(),
            todos: Vec::new(),
            x,
            y,
            w: DEFAULT_W,
            h: DEFAULT_H,
            color,
        });
        self.notes.last_mut().unwrap()
    }

    pub fn add_starter(&mut self, x: f32, y: f32) -> &mut Note {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        self.notes.push(Note {
            id,
            title: "Quick Notes".into(),
            text: "Drag the title bar to move me, or drag the bottom-right corner to resize.".into(),
            todos: vec![
                TodoItem { text: "Click a checkbox to check it off".into(), done: false },
                TodoItem { text: "Click + to create a new note".into(), done: false },
                TodoItem { text: "Click Edit to write text & todos".into(), done: false },
            ],
            x,
            y,
            w: 300.0,
            h: 270.0,
            color: "amber".into(),
        });
        self.notes.last_mut().unwrap()
    }

    pub fn remove_note(&mut self, id: u64) -> bool {
        let before = self.notes.len();
        self.notes.retain(|n| n.id != id);
        self.notes.len() != before
    }

    pub fn toggle_todo(&mut self, note_id: u64, todo_idx: usize) -> bool {
        if let Some(n) = self.notes.iter_mut().find(|n| n.id == note_id) {
            if let Some(t) = n.todos.get_mut(todo_idx) {
                t.done = !t.done;
                return true;
            }
        }
        false
    }
}

/// `notes.json` next to `wallpaper.toml`.
pub fn path(cfg_path: &Path) -> PathBuf {
    cfg_path.with_file_name("notes.json")
}

/// Read `notes.json`; missing file returns an empty `NotesFile` (no error).
pub fn load(p: &Path) -> Result<NotesFile, String> {
    match std::fs::read_to_string(p) {
        Ok(s) => {
            let mut f: NotesFile = serde_json::from_str(&s).map_err(|e| format!("notes.json: {e}"))?;
            let max_id = f.notes.iter().map(|n| n.id).max().unwrap_or(0);
            if f.next_id <= max_id {
                f.next_id = max_id + 1;
            }
            for n in &mut f.notes {
                n.clamp_size();
            }
            Ok(f)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(NotesFile { next_id: 1, notes: Vec::new() }),
        Err(e) => Err(format!("read {}: {e}", p.display())),
    }
}

/// Save `notes.json` cleanly via a temporary sibling file so concurrent readers never see half a file.
pub fn save(p: &Path, f: &NotesFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(f).map_err(|e| format!("encode notes: {e}"))?;
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, &text).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    if std::fs::rename(&tmp, p).is_err() {
        // Fallback if rename over an existing file fails on Windows due to a brief reader lock
        std::fs::write(p, &text).map_err(|e| format!("write {}: {e}", p.display()))?;
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(())
}

// ---------------- drawing & hit testing ----------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitKind {
    Move,
    Resize,
    New,
    Edit,
    Delete,
    Todo(usize),
    Body,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: HitKind,
}

fn push_hit(hits: &mut Vec<Hit>, x: f32, y: f32, w: f32, h: f32, s: f32, kind: HitKind) {
    hits.push(Hit { x: x * s, y: y * s, w: w * s, h: h * s, kind });
}

/// Truncate `text` to fit within `max_w` design pixels, appending `…` if cut.
fn truncate(c: &Canvas, face: Face, text: &str, px: f32, max_w: f32) -> String {
    if max_w <= 4.0 {
        return String::new();
    }
    if c.width(face, text, px) <= max_w {
        return text.to_string();
    }
    let ell = "…";
    let ell_w = c.width(face, ell, px);
    let mut out = String::new();
    for ch in text.chars() {
        out.push(ch);
        if c.width(face, &out, px) + ell_w > max_w {
            out.pop();
            break;
        }
    }
    out.push_str(ell);
    out
}

/// Word-wrap `text` into lines that fit within `max_w` design pixels.
fn wrap_lines(c: &Canvas, face: Face, text: &str, px: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    if max_w <= 8.0 {
        return lines;
    }
    for para in text.split('\n') {
        let para = para.trim_end_matches('\r');
        if para.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if c.width(face, &cand, px) <= max_w {
                cur = cand;
                continue;
            }
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
            }
            // Single word wider than the line: break by character
            if c.width(face, word, px) <= max_w {
                cur = word.to_string();
            } else {
                for ch in word.chars() {
                    cur.push(ch);
                    if c.width(face, &cur, px) > max_w && cur.chars().count() > 1 {
                        cur.pop();
                        lines.push(std::mem::take(&mut cur));
                        cur.push(ch);
                    }
                }
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

/// Render a single note card at scale `s` (= monitor DPI * notes.scale).
/// Returns the premultiplied RGBA image and clickable hit regions in device pixels.
pub fn draw(fonts: &Fonts, note: &Note, s: f32) -> (RgbaImage, Vec<Hit>) {
    let w = note.w.clamp(MIN_W, MAX_W);
    let h = note.h.clamp(MIN_H, MAX_H);
    let th = theme(&note.color);
    let mut c = Canvas::new(w, h, fonts, s);
    let mut hits = Vec::new();

    let radius = 14.0;
    let header_h = 36.0;
    let pad = 14.0;

    // Outer subtle border + card background
    c.rrect(0.0, 0.0, w, h, radius, th.border);
    c.rrect(1.0, 1.0, w - 2.0, h - 2.0, (radius - 1.0).max(0.0), th.card);

    // Header band
    c.rrect(1.0, 1.0, w - 2.0, header_h, (radius - 1.0).max(0.0), th.header);
    // Square off the bottom corners of the header
    c.rrect(1.0, header_h - 8.0, w - 2.0, 9.0, 0.0, th.header);
    c.hline(1.0, header_h + 1.0, w - 2.0, LINE);

    // Accent dot
    c.circle(pad + 4.0, header_h / 2.0 + 0.5, 4.5, th.accent);

    // Header action buttons (right to left): [×] [Edit] [+]
    let btn_y = 7.0;
    let btn_h = 22.0;
    let btn_bg: Rgba = [1.0, 1.0, 1.0, 0.10];

    let del_w = 22.0;
    let del_x = w - pad - del_w;
    c.rrect(del_x, btn_y, del_w, btn_h, 6.0, btn_bg);
    c.text_center(Face::Semibold, "×", del_x + del_w / 2.0, btn_y + 16.0, 14.0, DIM);
    push_hit(&mut hits, del_x, btn_y, del_w, btn_h, s, HitKind::Delete);

    let edit_w = 36.0;
    let edit_x = del_x - 5.0 - edit_w;
    c.rrect(edit_x, btn_y, edit_w, btn_h, 6.0, btn_bg);
    c.text_center(Face::Semibold, "Edit", edit_x + edit_w / 2.0, btn_y + 15.0, 11.0, WHITE);
    push_hit(&mut hits, edit_x, btn_y, edit_w, btn_h, s, HitKind::Edit);

    let add_w = 22.0;
    let add_x = edit_x - 5.0 - add_w;
    c.rrect(add_x, btn_y, add_w, btn_h, 6.0, btn_bg);
    c.text_center(Face::Semibold, "+", add_x + add_w / 2.0, btn_y + 16.0, 14.0, WHITE);
    push_hit(&mut hits, add_x, btn_y, add_w, btn_h, s, HitKind::New);

    // Title
    let title_x = pad + 15.0;
    let title_max_w = (add_x - title_x - 8.0).max(20.0);
    let title_str = if note.title.trim().is_empty() { "Note" } else { note.title.trim() };
    let title_fit = truncate(&c, Face::Semibold, title_str, 13.5, title_max_w);
    c.text(Face::Semibold, &title_fit, title_x, 23.0, 13.5, WHITE);

    // Header drag region (pushed after buttons so buttons take priority)
    push_hit(&mut hits, 0.0, 0.0, w, header_h + 1.0, s, HitKind::Move);

    // Bottom-right resize grip (pushed before body so it takes priority)
    let grip = 22.0;
    push_hit(&mut hits, w - grip, h - grip, grip, grip, s, HitKind::Resize);
    let grip_col: Rgba = [1.0, 1.0, 1.0, 0.35];
    c.line(w - 13.0, h - 5.0, w - 5.0, h - 13.0, 1.4, grip_col);
    c.line(w - 8.5, h - 5.0, w - 5.0, h - 8.5, 1.4, grip_col);

    // Body content area
    let content_x = pad;
    let content_w = (w - 2.0 * pad).max(40.0);
    let bottom_limit = h - 22.0; // leave room for resize grip & optional overflow note
    let mut y = header_h + 14.0;
    let mut overflow = 0usize;

    let has_text = !note.text.trim().is_empty();
    let has_todos = !note.todos.is_empty();

    if !has_text && !has_todos {
        c.text(Face::Regular, "Click Edit to add text or todos...", content_x, y + 12.0, 12.5, DIM);
    }

    // Normal text section
    if has_text {
        let px = 13.0;
        let line_h = 18.0;
        let lines = wrap_lines(&c, Face::Regular, &note.text, px, content_w);
        for line in lines {
            if y + line_h > bottom_limit {
                overflow += 1;
                continue;
            }
            if !line.is_empty() {
                c.text(Face::Regular, &line, content_x, y + 12.5, px, WHITE);
            }
            y += line_h;
        }
    }

    // Divider between normal text and todo list
    if has_text && has_todos && y + 14.0 < bottom_limit {
        y += 5.0;
        c.hline(content_x, y, content_w, LINE);
        y += 9.0;
    }

    // Todo list section
    if has_todos {
        let px = 12.5;
        let box_sz = 14.0;
        let text_x = content_x + box_sz + 8.0;
        let text_w = (content_w - box_sz - 8.0).max(20.0);
        let row_h = 22.0;

        for (idx, item) in note.todos.iter().enumerate() {
            if y + row_h > bottom_limit {
                overflow += 1;
                continue;
            }
            let by = y + (row_h - box_sz) / 2.0 - 1.0;
            if item.done {
                c.rrect(content_x, by, box_sz, box_sz, 4.0, th.accent);
                let chk: Rgba = [0.06, 0.06, 0.08, 0.95];
                c.line(content_x + 3.2, by + 7.2, content_x + 6.0, by + 10.2, 1.8, chk);
                c.line(content_x + 6.0, by + 10.2, content_x + 11.0, by + 4.2, 1.8, chk);
            } else {
                c.rrect(content_x, by, box_sz, box_sz, 4.0, [1.0, 1.0, 1.0, 0.28]);
                c.rrect(content_x + 1.4, by + 1.4, box_sz - 2.8, box_sz - 2.8, 2.8, th.card);
            }

            let label = truncate(&c, Face::Regular, &item.text, px, text_w);
            let col = if item.done { [1.0, 1.0, 1.0, 0.44] } else { WHITE };
            let base_y = y + 14.5;
            let end_x = c.text(Face::Regular, &label, text_x, base_y, px, col);
            if item.done && end_x > text_x {
                c.line(text_x, base_y - 4.0, end_x, base_y - 4.0, 1.1, [1.0, 1.0, 1.0, 0.36]);
            }

            // Clicking anywhere on this todo row toggles it
            push_hit(&mut hits, content_x - 2.0, y, content_w + 4.0, row_h, s, HitKind::Todo(idx));
            y += row_h;
        }
    }

    // Footer status (todo progress or overflow hint)
    if overflow > 0 {
        let msg = format!("+{overflow} more — drag corner to resize");
        let fit = truncate(&c, Face::Regular, &msg, 10.5, content_w - 20.0);
        c.text(Face::Regular, &fit, content_x, h - 7.0, 10.5, DIM);
    } else if has_todos {
        let done = note.todos.iter().filter(|t| t.done).count();
        let msg = format!("{done}/{} done", note.todos.len());
        c.text(Face::Regular, &msg, content_x, h - 7.0, 10.5, [1.0, 1.0, 1.0, 0.42]);
    }

    // Body hit area (lowest priority, for double-click to edit)
    push_hit(&mut hits, 0.0, header_h + 1.0, w, h - header_h - 1.0, s, HitKind::Body);

    (c.img, hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_file_crud_and_persistence() {
        let dir = std::env::temp_dir().join(format!("rwall-notes-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("notes.json");

        // Missing file loads as empty
        let mut f = load(&p).unwrap();
        assert!(f.notes.is_empty());

        let n = f.add_starter(100.0, 120.0);
        let id1 = n.id;
        assert_eq!(id1, 1);
        assert!(!n.text.is_empty());
        assert_eq!(n.todos.len(), 3);

        let n2 = f.add_note(140.0, 160.0);
        n2.title = "Shopping".into();
        n2.text = "Milk and eggs".into();
        n2.todos.push(TodoItem { text: "Buy coffee".into(), done: false });
        let id2 = n2.id;
        assert_eq!(id2, 2);

        assert!(f.toggle_todo(id2, 0));
        assert!(f.notes[1].todos[0].done);

        save(&p, &f).unwrap();
        let loaded = load(&p).unwrap();
        assert_eq!(loaded, f);

        assert!(f.remove_note(id1));
        assert_eq!(f.notes.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn note_draws_with_all_hit_regions() {
        let fonts = Fonts::load().unwrap();
        let mut f = NotesFile::default();
        f.add_starter(40.0, 40.0);
        let note = &f.notes[0];
        let (img, hits) = draw(&fonts, note, 1.0);
        assert_eq!(img.dimensions(), (300, 270));
        assert!(hits.iter().any(|h| h.kind == HitKind::Move));
        assert!(hits.iter().any(|h| h.kind == HitKind::Resize));
        assert!(hits.iter().any(|h| h.kind == HitKind::New));
        assert!(hits.iter().any(|h| h.kind == HitKind::Edit));
        assert!(hits.iter().any(|h| h.kind == HitKind::Delete));
        assert!(hits.iter().any(|h| h.kind == HitKind::Todo(0)));
        assert!(hits.iter().any(|h| h.kind == HitKind::Todo(2)));
        assert!(hits.iter().any(|h| h.kind == HitKind::Body));
    }

    #[test]
    fn note_clamps_dimensions() {
        let mut n = Note {
            id: 1,
            title: "Tiny".into(),
            text: String::new(),
            todos: Vec::new(),
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 9999.0,
            color: "sky".into(),
        };
        n.clamp_size();
        assert_eq!(n.w, MIN_W);
        assert_eq!(n.h, MAX_H);
    }
}
