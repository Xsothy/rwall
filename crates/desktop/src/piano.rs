//! Piano panel at the bottom of the screen: click keys to hear them, open a sheet (.txt)
//! and let it play itself while each key lights up with its name, learn it in Wait mode
//! (the song waits for you to play each key), or train your ear (name the mystery note).
//! Drawn on the CPU like the weather widget, only when something changes.
use crate::config::PianoCfg;
use crate::synth::{Msg, Synth};
use crate::widget::{Canvas, Face, Fonts, Rgba, DIM, WARM, WHITE};
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const SOLFEGE: [&str; 12] = ["Do", "Do#", "Re", "Re#", "Mi", "Fa", "Fa#", "Sol", "Sol#", "La", "La#", "Si"];
const SPEEDS: [f32; 4] = [1.0, 0.75, 0.5, 0.25];

/// "C4" for MIDI note 60.
pub fn note_name(n: u8) -> String {
    format!("{}{}", NAMES[n as usize % 12], n as i32 / 12 - 1)
}

fn is_black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

/// `C4`, `F#3`, `Bb5`, `e` (octave 4 when left out) -> MIDI note.
pub fn parse_note(s: &str) -> Option<u8> {
    let mut chars = s.chars();
    let semi = match chars.next()?.to_ascii_uppercase() {
        'C' => 0, 'D' => 2, 'E' => 4, 'F' => 5, 'G' => 7, 'A' => 9, 'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (acc, rest) = match rest.chars().next() {
        Some('#') => (1, &rest[1..]),
        Some('b') => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let oct: i32 = if rest.is_empty() { 4 } else { rest.parse().ok()? };
    let n = 12 * (oct + 1) + semi + acc;
    (21..=108).contains(&n).then_some(n as u8)
}

/// `2`, `0.5`, `1/2` beats.
fn parse_beats(s: &str) -> Option<f32> {
    let b = match s.split_once('/') {
        Some((a, b)) => a.trim().parse::<f32>().ok()? / b.trim().parse::<f32>().ok()?,
        None => s.trim().parse().ok()?,
    };
    (b > 0.0 && b <= 64.0).then_some(b)
}

/// One step of a sheet: notes struck together (none = rest), held for `beats`.
#[derive(Debug)]
pub struct Step {
    pub notes: Vec<u8>,
    pub beats: f32,
}

#[derive(Debug)]
pub struct Sheet {
    pub title: String,
    pub bpm: f32,
    pub steps: Vec<Step>,
}

/// Sheet format (one or more steps per line, `#` starts a comment):
/// ```text
/// title Twinkle Twinkle
/// tempo 100
/// C4 C4 G4 G4 | A4 A4 G4:2      <- :2 = two beats (default 1, also 0.5 or 1/2)
/// C4+E4+G4:2  R  -:2            <- + = chord, R or - = rest
/// ```
pub fn parse_sheet(text: &str, default_title: &str) -> Result<Sheet, String> {
    let mut sheet = Sheet { title: default_title.to_string(), bpm: 90.0, steps: Vec::new() };
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        let mut words = line.split_whitespace();
        let Some(first) = words.next() else { continue };
        let key = first.trim_end_matches(':').to_ascii_lowercase();
        if key == "title" {
            sheet.title = line[first.len()..].trim().trim_start_matches(':').trim().to_string();
            continue;
        }
        if key == "tempo" || key == "bpm" {
            let v = line[first.len()..].trim().trim_start_matches(':').trim();
            sheet.bpm = v.parse::<f32>().map_err(|_| format!("line {}: tempo needs a number, got '{v}'", i + 1))?.clamp(20.0, 400.0);
            continue;
        }
        for tok in line.split_whitespace() {
            if tok.starts_with('#') || tok.starts_with("//") {
                break;
            }
            if tok.chars().all(|c| c == '|') {
                continue;
            }
            let (body, beats) = match tok.split_once(':') {
                Some((b, d)) => (b, parse_beats(d).ok_or_else(|| format!("line {}: bad length in '{tok}'", i + 1))?),
                None => (tok, 1.0),
            };
            let notes = if matches!(body, "R" | "r" | "-") {
                Vec::new()
            } else {
                body.split('+')
                    .map(|n| parse_note(n).ok_or_else(|| format!("line {}: '{n}' is not a note (try C4, F#3, Bb4)", i + 1)))
                    .collect::<Result<_, _>>()?
            };
            sheet.steps.push(Step { notes, beats });
        }
    }
    if sheet.steps.is_empty() {
        return Err("no notes in this sheet".into());
    }
    Ok(sheet)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HitKind {
    /// open / close the keyboard
    Toggle,
    Key(u8),
    Open,
    Play,
    Speed,
    Names,
    Loop,
    /// learn a song: it waits for you to play each key
    Wait,
    /// ear training on/off, and its buttons
    Ear,
    Level,
    Refer,
    Replay,
}

/// Clickable area in panel pixels.
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: HitKind,
}

/// Ear-training levels: name and the notes they ask about.
const LEVELS: [&str; 5] = ["C D E", "C to G", "C major", "+ sharps", "2 octaves"];

fn level_notes(level: usize) -> Vec<u8> {
    match level {
        0 => vec![60, 62, 64],
        1 => vec![60, 62, 64, 65, 67],
        2 => vec![60, 62, 64, 65, 67, 69, 71, 72],
        3 => (60..=72).collect(),
        _ => (48..=72).collect(),
    }
}

/// A colour on a key: the next key to play (Wait), or a right / wrong answer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mark {
    Hint,
    Right,
    Wrong,
}

/// Ear training: a mystery note to name by clicking its key.
struct Quiz {
    level: usize,
    /// play middle C first, as "home" to compare with
    refer: bool,
    target: u8,
    answered: bool,
    right: bool,
    score: u32,
    total: u32,
    streak: u32,
    best: u32,
    next_at: Option<Instant>,
    rng: u64,
}

impl Quiz {
    fn pick(&mut self, notes: &[u8]) -> u8 {
        // xorshift: plenty random for this, never the same note twice in a row
        loop {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 7;
            self.rng ^= self.rng << 17;
            let n = notes[(self.rng % notes.len() as u64) as usize];
            if n != self.target || notes.len() == 1 {
                return n;
            }
        }
    }
}

/// Wait mode: which step of the sheet is next, and which of its keys you've played.
struct WaitState {
    idx: usize,
    got: Vec<u8>,
    round: u32,
}

struct Playback {
    idx: usize,
    next: Instant,
    off: Instant,
    sounding: Vec<u8>,
    /// 1 on the first time through, 2 on the first repeat...
    round: u32,
}

pub struct Piano {
    pub open: bool,
    pub dirty: bool,
    names: bool,
    /// start over when the sheet ends
    looped: bool,
    speed: usize,
    low: u8,
    high: u8,
    volume: f32,
    /// folder of recorded notes (None = built-in sound)
    samples: Option<PathBuf>,
    sheet: Option<Sheet>,
    sheet_path: Option<PathBuf>,
    play: Option<Playback>,
    /// how many sources (mouse, sheet) hold each key down
    lit: [u8; 128],
    /// notes of the last step / click, shown as "now playing"
    last: Vec<u8>,
    mouse: Option<u8>,
    synth: Option<Synth>,
    dialog: Option<Receiver<Option<PathBuf>>>,
    status: String,
    status_err: bool,
    /// Wait is switched on (Play then waits for you), and the song being learnt
    wait_mode: bool,
    wait: Option<WaitState>,
    quiz: Option<Quiz>,
    /// coloured keys, until a time (None = until changed)
    marks: Vec<(u8, Mark, Option<Instant>)>,
    /// sounds to play without lighting their key (so the quiz doesn't give the answer away)
    sched: Vec<(Instant, u8, bool)>,
}

impl Piano {
    pub fn new() -> Self {
        Self {
            open: false, dirty: true, names: true, looped: true, speed: 0, low: 48, high: 84, volume: 1.0, samples: None,
            sheet: None, sheet_path: None, play: None, lit: [0; 128], last: Vec::new(), mouse: None,
            synth: None, dialog: None, status: String::new(), status_err: false,
            wait_mode: false, wait: None, quiz: None, marks: Vec::new(), sched: Vec::new(),
        }
    }

    /// Key range and volume from `[piano]`.
    pub fn configure(&mut self, cfg: &PianoCfg) {
        let mut low = cfg.low.clamp(21, 96);
        if is_black(low) {
            low -= 1;
        }
        let mut high = cfg.high.clamp(low + 12, 108);
        if is_black(high) {
            high += 1;
        }
        if cfg.samples != self.samples {
            self.samples = cfg.samples.clone();
            self.synth = None; // reopened with the new sound on the next note
        }
        if (low, high, cfg.volume) != (self.low, self.high, self.volume) {
            (self.low, self.high, self.volume) = (low, high, cfg.volume.clamp(0.0, 1.0));
            self.dirty = true;
        }
    }

    pub fn set_open(&mut self, open: bool) {
        if open == self.open {
            return;
        }
        self.open = open;
        self.dirty = true;
        if open {
            self.start_audio(); // load the sound now, so the first key plays at once
        } else {
            self.stop();
            self.mouse_up();
            self.synth = None; // closes the audio device
        }
    }

    fn set_status(&mut self, msg: impl Into<String>, err: bool) {
        self.status = msg.into();
        self.status_err = err;
        self.dirty = true;
    }

    fn start_audio(&mut self) {
        if cfg!(test) {
            return; // tests stay silent
        }
        if self.synth.is_none() {
            match Synth::start(self.samples.clone()) {
                Ok(s) => self.synth = Some(s),
                Err(e) => {
                    crate::log(&format!("piano: {e}"));
                    self.set_status(e, true);
                }
            }
        }
    }

    fn note_on(&mut self, n: u8) {
        self.start_audio();
        if let Some(s) = &self.synth {
            s.send(Msg::On(n, self.volume));
        }
        self.lit[n as usize] = self.lit[n as usize].saturating_add(1);
        self.dirty = true;
    }

    fn note_off(&mut self, n: u8) {
        if let Some(s) = &self.synth {
            s.send(Msg::Off(n));
        }
        self.lit[n as usize] = self.lit[n as usize].saturating_sub(1);
        self.dirty = true;
    }

    /// A sound only: the key doesn't light up.
    fn sound(&mut self, n: u8, on: bool) {
        self.start_audio();
        if let Some(s) = &self.synth {
            s.send(if on { Msg::On(n, self.volume) } else { Msg::Off(n) });
        }
    }

    fn schedule(&mut self, at: Instant, n: u8, secs: f32) {
        self.sched.push((at, n, true));
        self.sched.push((at + Duration::from_secs_f32(secs), n, false));
    }

    fn mark(&mut self, n: u8, m: Mark, secs: Option<f32>) {
        self.marks.retain(|(k, _, _)| *k != n);
        self.marks.push((n, m, secs.map(|s| Instant::now() + Duration::from_secs_f32(s))));
        self.dirty = true;
    }

    fn clear_marks(&mut self, m: Mark) {
        self.marks.retain(|(_, k, _)| *k != m);
        self.dirty = true;
    }

    fn mark_of(&self, n: u8) -> Option<Mark> {
        // a wrong answer shows over a hint, a right one over both
        [Mark::Wrong, Mark::Right, Mark::Hint].into_iter().find(|m| self.marks.iter().any(|(k, mk, _)| *k == n && mk == m))
    }

    /// Mouse is down on key `n` (dragging across keys plays each one).
    pub fn press(&mut self, n: u8) {
        if self.mouse == Some(n) {
            return;
        }
        self.mouse_up();
        self.mouse = Some(n);
        self.last = vec![n];
        self.note_on(n);
        if self.quiz.as_ref().is_some_and(|q| !q.answered) {
            self.answer(n);
        } else if self.wait.is_some() {
            self.wait_press(n);
        }
    }

    // ---------------- ear training ----------------

    pub fn toggle_ear(&mut self) {
        if self.quiz.take().is_some() {
            self.sched.clear();
            self.marks.clear();
            self.set_status("", false);
            return;
        }
        self.stop();
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
        self.quiz = Some(Quiz { level: 0, refer: true, target: 0, answered: false, right: false, score: 0, total: 0, streak: 0, best: 0, next_at: None, rng: seed });
        self.new_question();
    }

    fn quiz_notes(&self, level: usize) -> Vec<u8> {
        let v: Vec<u8> = level_notes(level).into_iter().filter(|n| (self.low..=self.high).contains(n)).collect();
        if v.is_empty() { vec![60] } else { v }
    }

    fn new_question(&mut self) {
        let Some(level) = self.quiz.as_ref().map(|q| q.level) else { return };
        let notes = self.quiz_notes(level);
        let q = self.quiz.as_mut().unwrap();
        q.target = q.pick(&notes);
        q.answered = false;
        q.next_at = None;
        self.marks.clear();
        self.sched.clear();
        self.last.clear();
        self.play_question();
    }

    /// C first (if on), then the mystery note.
    fn play_question(&mut self) {
        let Some((target, refer)) = self.quiz.as_ref().map(|q| (q.target, q.refer)) else { return };
        let t = Instant::now() + Duration::from_millis(150);
        if refer {
            self.schedule(t, 60, 0.7);
            self.schedule(t + Duration::from_millis(1000), target, 1.2);
        } else {
            self.schedule(t, target, 1.2);
        }
        self.dirty = true;
    }

    pub fn replay(&mut self) {
        self.sched.clear();
        self.play_question();
    }

    pub fn cycle_level(&mut self) {
        if let Some(q) = self.quiz.as_mut() {
            q.level = (q.level + 1) % LEVELS.len();
            q.streak = 0;
        }
        self.new_question();
    }

    pub fn toggle_refer(&mut self) {
        if let Some(q) = self.quiz.as_mut() {
            q.refer = !q.refer;
        }
        self.dirty = true;
    }

    fn answer(&mut self, n: u8) {
        let Some(q) = self.quiz.as_mut() else { return };
        let target = q.target;
        q.answered = true;
        q.total += 1;
        q.right = n == target;
        if q.right {
            q.score += 1;
            q.streak += 1;
            q.best = q.best.max(q.streak);
            q.next_at = Some(Instant::now() + Duration::from_millis(1500));
        } else {
            q.streak = 0;
            q.next_at = Some(Instant::now() + Duration::from_millis(3000));
        }
        let right = q.right;
        self.sched.clear();
        if right {
            self.mark(n, Mark::Right, None);
        } else {
            self.mark(n, Mark::Wrong, None);
            self.mark(target, Mark::Right, None);
            // let the ear hear the difference: the right note, a moment after yours
            self.schedule(Instant::now() + Duration::from_millis(700), target, 1.1);
        }
    }

    // ---------------- wait mode ----------------

    pub fn toggle_wait(&mut self) {
        self.wait_mode = !self.wait_mode;
        if !self.wait_mode && self.wait.is_some() {
            self.stop();
        }
        self.dirty = true;
    }

    /// First step at or after `from` that has notes (rests are skipped in Wait mode).
    fn next_notes(&self, from: usize) -> Option<usize> {
        let sheet = self.sheet.as_ref()?;
        (from..sheet.steps.len()).find(|&i| !sheet.steps[i].notes.is_empty())
    }

    fn start_wait(&mut self) {
        let Some(first) = self.next_notes(0) else { return };
        self.wait = Some(WaitState { idx: first, got: Vec::new(), round: 1 });
        self.show_hints();
        self.set_status("", false);
    }

    fn show_hints(&mut self) {
        self.clear_marks(Mark::Hint);
        let notes = match (&self.wait, &self.sheet) {
            (Some(w), Some(sh)) => sh.steps[w.idx].notes.clone(),
            _ => return,
        };
        let got = self.wait.as_ref().map(|w| w.got.clone()).unwrap_or_default();
        // a key you just pressed wrongly may be the next one to play: show it blue, not red
        self.marks.retain(|(k, m, _)| !(*m == Mark::Wrong && notes.contains(k)));
        for n in notes.into_iter().filter(|n| !got.contains(n)) {
            self.marks.push((n, Mark::Hint, None));
        }
        self.dirty = true;
    }

    fn wait_press(&mut self, n: u8) {
        let need = match (&self.wait, &self.sheet) {
            (Some(w), Some(sh)) => sh.steps[w.idx].notes.clone(),
            _ => return,
        };
        if !need.contains(&n) {
            self.mark(n, Mark::Wrong, Some(0.45));
            return;
        }
        let w = self.wait.as_mut().unwrap();
        if !w.got.contains(&n) {
            w.got.push(n);
        }
        if need.iter().all(|k| w.got.contains(k)) {
            let from = w.idx + 1;
            match self.next_notes(from) {
                Some(i) => {
                    let w = self.wait.as_mut().unwrap();
                    w.idx = i;
                    w.got.clear();
                }
                None if self.looped => {
                    let first = self.next_notes(0).unwrap_or(0);
                    let w = self.wait.as_mut().unwrap();
                    w.idx = first;
                    w.got.clear();
                    w.round += 1;
                }
                None => {
                    self.wait = None;
                    self.clear_marks(Mark::Hint);
                    self.set_status("Well done \u{2014} you played the whole song!", false);
                    return;
                }
            }
        }
        self.show_hints();
    }

    pub fn mouse_up(&mut self) {
        if let Some(n) = self.mouse.take() {
            self.note_off(n);
        }
    }

    pub fn load(&mut self, path: &Path) {
        self.stop();
        let title = path.file_stem().map_or("Sheet".into(), |s| s.to_string_lossy().into_owned());
        match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| parse_sheet(&t, &title)) {
            Ok(sheet) => {
                crate::log(&format!("piano: loaded {} ({} steps, {} bpm)", path.display(), sheet.steps.len(), sheet.bpm));
                self.sheet = Some(sheet);
                self.sheet_path = Some(path.to_path_buf());
                self.set_status("", false);
            }
            Err(e) => {
                crate::log(&format!("piano: {}: {e}", path.display()));
                self.set_status(format!("{title}: {e}"), true);
            }
        }
    }

    /// Windows "Open" dialog on its own thread, so the wallpaper keeps running.
    pub fn choose_file(&mut self) {
        if self.dialog.is_some() {
            return;
        }
        let dir = self.sheet_path.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::desktop::pick_file("Choose a piano sheet", dir.as_deref()));
        });
        self.dialog = Some(rx);
        self.set_status("Choosing a sheet\u{2026}", false);
    }

    pub fn toggle_play(&mut self) {
        if self.play.is_some() || self.wait.is_some() {
            self.stop();
        } else if self.sheet.is_none() {
            self.choose_file();
        } else if self.wait_mode {
            self.start_wait();
        } else {
            let now = Instant::now();
            self.play = Some(Playback { idx: 0, next: now, off: now, sounding: Vec::new(), round: 1 });
            self.set_status("", false);
        }
    }

    pub fn stop(&mut self) {
        if let Some(p) = self.play.take() {
            for n in p.sounding {
                self.note_off(n);
            }
            self.dirty = true;
        }
        if self.wait.take().is_some() {
            self.clear_marks(Mark::Hint);
        }
    }

    pub fn cycle_speed(&mut self) {
        self.speed = (self.speed + 1) % SPEEDS.len();
        self.dirty = true;
    }

    pub fn toggle_names(&mut self) {
        self.names = !self.names;
        self.dirty = true;
    }

    pub fn toggle_loop(&mut self) {
        self.looped = !self.looped;
        self.dirty = true;
    }

    /// Advance auto-play and pick up the file dialog's answer. Call every few ms.
    pub fn tick(&mut self, now: Instant) {
        if let Some(rx) = &self.dialog {
            match rx.try_recv() {
                Ok(pick) => {
                    self.dialog = None;
                    match pick {
                        Some(p) => self.load(&p),
                        None => self.set_status("", false),
                    }
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.dialog = None,
            }
        }
        // quiz sounds and coloured keys that run out
        if self.sched.iter().any(|e| e.0 <= now) {
            let (due, later): (Vec<_>, Vec<_>) = self.sched.drain(..).partition(|e| e.0 <= now);
            self.sched = later;
            for (_, n, on) in due {
                self.sound(n, on);
            }
        }
        if self.marks.iter().any(|m| m.2.is_some_and(|t| t <= now)) {
            self.marks.retain(|m| m.2.is_none_or(|t| t > now));
            self.dirty = true;
        }
        if self.quiz.as_ref().and_then(|q| q.next_at).is_some_and(|t| t <= now) {
            self.new_question();
        }
        let Some(p) = self.play.as_mut() else { return };
        if now >= p.off && !p.sounding.is_empty() {
            let notes = std::mem::take(&mut p.sounding);
            for n in notes {
                self.note_off(n);
            }
        }
        let (Some(p), Some(sheet)) = (self.play.as_mut(), self.sheet.as_ref()) else { return };
        if now < p.next {
            return;
        }
        let Some(step) = sheet.steps.get(p.idx) else {
            if self.looped {
                // one beat of silence, then from the top
                p.idx = 0;
                p.round += 1;
                p.next = now + Duration::from_secs_f32(60.0 / sheet.bpm / SPEEDS[self.speed]);
                self.dirty = true;
                return;
            }
            self.stop();
            self.set_status("Finished \u{2014} press Play to hear it again", false);
            return;
        };
        let dur = Duration::from_secs_f32(step.beats * 60.0 / sheet.bpm / SPEEDS[self.speed]);
        let start = if now - p.next > Duration::from_millis(100) { now } else { p.next };
        p.next = start + dur;
        p.off = start + dur.mul_f32(0.9); // small gap so repeated notes are heard as two
        p.idx += 1;
        let notes = step.notes.clone();
        p.sounding = notes.clone();
        if !notes.is_empty() {
            self.last = notes.clone();
        }
        for n in notes {
            self.note_on(n);
        }
        self.dirty = true;
    }

    /// Render at device scale `s`: the keyboard when open, else a small tab.
    pub fn draw(&self, fonts: &Fonts, s: f32) -> (RgbaImage, Vec<Hit>) {
        if !self.open {
            let (w, h) = (104.0, 34.0);
            let mut c = Canvas::new(w, h, fonts, s);
            c.rrect(0.0, 0.0, w, h, h / 2.0, [0.06, 0.07, 0.10, 0.62]);
            c.text_center(Face::Semibold, "\u{266A} Piano", w / 2.0, 22.5, 13.0, WHITE);
            return (c.img, vec![Hit { x: 0.0, y: 0.0, w: w * s, h: h * s, kind: HitKind::Toggle }]);
        }
        const WK: f32 = 30.0; // white key width / height (black keys: see draw_keys)
        const KH: f32 = 132.0;
        const PAD: f32 = 16.0;
        const TOP: f32 = 74.0;
        let whites: Vec<u8> = (self.low..=self.high).filter(|n| !is_black(*n)).collect();
        let kw = whites.len() as f32 * WK;
        let w = (kw + 2.0 * PAD).max(640.0);
        let h = TOP + KH + PAD;
        let mut c = Canvas::new(w, h, fonts, s);
        c.rrect(0.0, 0.0, w, h, 16.0, [0.06, 0.07, 0.10, 0.72]);
        let mut hits = Vec::new();
        let mut hit = |x: f32, y: f32, hw: f32, hh: f32, kind| hits.push(Hit { x: x * s, y: y * s, w: hw * s, h: hh * s, kind });

        // ---- header row 1: title, buttons, close ----
        let mut x = c.text(Face::Semibold, "\u{266A} Piano", PAD, 31.0, 15.0, WHITE) + 14.0;
        let playing = self.play.is_some() || self.wait.is_some();
        let speed = format!("{}\u{00D7}", SPEEDS[self.speed]);
        let level = self.quiz.as_ref().map_or(String::new(), |q| format!("Level {}: {}", q.level + 1, LEVELS[q.level]));
        let chips: Vec<(&str, bool, HitKind)> = match &self.quiz {
            Some(q) => vec![
                ("Ear training", true, HitKind::Ear),
                (&level, false, HitKind::Level),
                ("C first", q.refer, HitKind::Refer),
                ("\u{21BB} Replay", false, HitKind::Replay),
            ],
            None => vec![
                ("Open sheet\u{2026}", self.dialog.is_some(), HitKind::Open),
                (if playing { "\u{25A0} Stop" } else { "\u{25B6} Play" }, playing, HitKind::Play),
                ("Wait", self.wait_mode, HitKind::Wait),
                (&speed, self.speed != 0, HitKind::Speed),
                ("\u{21BB} Loop", self.looped, HitKind::Loop),
                ("Names", self.names, HitKind::Names),
                ("Ear", false, HitKind::Ear),
            ],
        };
        for (label, active, kind) in chips {
            let cw = c.width(Face::Regular, label, 12.0) + 22.0;
            let bg = if active { [1.0, 0.86, 0.5, 0.32] } else { [1.0, 1.0, 1.0, 0.09] };
            c.rrect(x, 13.0, cw, 24.0, 12.0, bg);
            c.text_center(if active { Face::Semibold } else { Face::Regular }, label, x + cw / 2.0, 29.5, 12.0, if active { WHITE } else { DIM });
            hit(x, 13.0, cw, 24.0, kind);
            x += cw + 6.0;
        }
        // close button, like the weather widget's
        let (cx0, cy0, cs) = (w - 30.0, 15.0, 20.0);
        c.rrect(cx0, cy0, cs, cs, cs / 2.0, [1.0, 1.0, 1.0, 0.10]);
        c.rrect(cx0 + 6.0, cy0 + cs / 2.0 - 0.75, cs - 12.0, 1.5, 0.75, DIM);
        hit(cx0 - 4.0, 0.0, cs + 10.0, 44.0, HitKind::Toggle);

        // ---- header row 2: what's happening (left), the note / score (right) ----
        const ROW2: f32 = 58.0;
        // in the quiz, names stay hidden until you've answered
        let names = self.names && self.quiz.as_ref().is_none_or(|q| q.answered);
        let right = w - PAD;
        if let Some(q) = &self.quiz {
            let score = format!("{}/{}  \u{00B7}  streak {}  \u{00B7}  best {}", q.score, q.total, q.streak, q.best);
            let sw = c.width(Face::Semibold, &score, 13.0);
            c.text_right(Face::Semibold, &score, right, ROW2, 13.0, WARM);
            let name = |n: u8| format!("{} \u{00B7} {}", note_name(n), SOLFEGE[n as usize % 12]);
            let (msg, col): (String, Rgba) = if !q.answered {
                ((if q.refer { "First C, then the mystery note. Which key is it?" } else { "Which key is this note?" }).into(), WHITE)
            } else if q.right {
                (format!("\u{2713} Yes! {}", name(q.target)), [0.55, 0.95, 0.6, 1.0])
            } else {
                (format!("\u{2717} That was {}, listen again", name(q.target)), [1.0, 0.62, 0.55, 1.0])
            };
            c.text(Face::Regular, &fit(&c, &msg, right - sw - 16.0 - PAD), PAD, ROW2, 12.0, col);
            return self.draw_keys(c, hits, s, whites, kw, w, names);
        }
        // now playing: "E4 · Mi"
        let now_txt = match (self.last.is_empty(), names) {
            (true, _) => String::new(),
            (false, false) => "?".into(),
            (false, true) if self.last.len() == 1 => format!("{} \u{00B7} {}", note_name(self.last[0]), SOLFEGE[self.last[0] as usize % 12]),
            (false, true) => self.last.iter().map(|n| note_name(*n)).collect::<Vec<_>>().join(" "),
        };
        let now_w = c.width(Face::Semibold, &now_txt, 15.0);
        c.text_right(Face::Semibold, &now_txt, right, ROW2, 15.0, WARM);
        // sheet title + progress, or a message
        let (info, col): (String, Rgba) = if !self.status.is_empty() {
            (self.status.clone(), if self.status_err { [1.0, 0.62, 0.55, 0.95] } else { DIM })
        } else if let (Some(wt), Some(sh)) = (&self.wait, &self.sheet) {
            let round = if wt.round > 1 { format!(" \u{00B7} loop {}", wt.round) } else { String::new() };
            (format!("Play the blue key \u{2014} {}  {}/{}{round}", sh.title, wt.idx + 1, sh.steps.len()), WHITE)
        } else if let Some(sh) = &self.sheet {
            let pos = self.play.as_ref().map_or(String::new(), |p| {
                let round = if p.round > 1 { format!(" \u{00B7} loop {}", p.round) } else { String::new() };
                format!("  {}/{}{round}", p.idx, sh.steps.len())
            });
            (format!("{}{pos}", sh.title), DIM)
        } else if self.wait_mode {
            ("Wait is on: open a sheet and press Play \u{2014} it waits for you to play each key".into(), DIM)
        } else {
            ("Click a key, open a sheet, or try Ear training".into(), DIM)
        };
        let avail = right - now_w - 16.0 - PAD;
        c.text(Face::Regular, &fit(&c, &info, avail), PAD, ROW2, 12.0, col);
        self.draw_keys(c, hits, s, whites, kw, w, names)
    }

    /// The keyboard itself, below the header.
    #[allow(clippy::too_many_arguments)]
    fn draw_keys(&self, mut c: Canvas, mut hits: Vec<Hit>, s: f32, whites: Vec<u8>, kw: f32, w: f32, names: bool) -> (RgbaImage, Vec<Hit>) {
        const WK: f32 = 30.0;
        const KH: f32 = 132.0;
        const BW: f32 = 18.0;
        const BH: f32 = 84.0;
        const TOP: f32 = 74.0;
        let mut hit = |x: f32, y: f32, hw: f32, hh: f32, kind| hits.push(Hit { x: x * s, y: y * s, w: hw * s, h: hh * s, kind });
        // ---- keys ----
        let x0 = ((w - kw) / 2.0).round();
        let mut black_hits = Vec::new();
        let mut white_hits = Vec::new();
        for (i, &n) in whites.iter().enumerate() {
            let kx = x0 + i as f32 * WK;
            let lit = self.lit[n as usize] > 0;
            let fill = match self.mark_of(n) {
                Some(Mark::Wrong) => [0.95, 0.45, 0.40, 1.0],
                Some(Mark::Right) => [0.45, 0.85, 0.50, 1.0],
                Some(Mark::Hint) if !lit => [0.50, 0.72, 1.0, 1.0],
                _ if lit => [1.0, 0.78, 0.38, 1.0],
                _ => [0.95, 0.95, 0.93, 0.97],
            };
            let lit = lit || self.mark_of(n).is_some();
            c.rrect(kx + 1.0, TOP, WK - 2.0, KH, 4.0, fill);
            if n == 60 {
                // middle C: a small blue dot to find your way
                c.rrect(kx + WK / 2.0 - 2.5, TOP + KH - 34.0, 5.0, 5.0, 2.5, [0.25, 0.45, 0.95, 0.85]);
            }
            if names {
                let (face, lbl) = if n % 12 == 0 { (Face::Semibold, note_name(n)) } else { (Face::Regular, NAMES[n as usize % 12].to_string()) };
                let col = if lit { [0.35, 0.16, 0.0, 0.95] } else { [0.10, 0.10, 0.14, 0.6] };
                c.text_center(face, &lbl, kx + WK / 2.0, TOP + KH - 10.0, 11.0, col);
            }
            white_hits.push((kx, TOP, WK, KH, HitKind::Key(n)));
        }
        for n in self.low + 1..=self.high {
            if !is_black(n) {
                continue;
            }
            let Some(i) = whites.iter().position(|&wn| wn == n - 1) else { continue };
            let kx = x0 + (i + 1) as f32 * WK - BW / 2.0;
            let lit = self.lit[n as usize] > 0;
            let fill = match self.mark_of(n) {
                Some(Mark::Wrong) => [0.85, 0.30, 0.26, 1.0],
                Some(Mark::Right) => [0.25, 0.70, 0.35, 1.0],
                Some(Mark::Hint) if !lit => [0.30, 0.52, 0.95, 1.0],
                _ if lit => [1.0, 0.62, 0.22, 1.0],
                _ => [0.07, 0.07, 0.09, 0.98],
            };
            let lit = lit || self.mark_of(n).is_some();
            c.rrect(kx, TOP, BW, BH, 3.0, fill);
            if names {
                let col = if lit { [0.25, 0.10, 0.0, 0.95] } else { [1.0, 1.0, 1.0, 0.55] };
                c.text_center(Face::Regular, NAMES[n as usize % 12], kx + BW / 2.0, TOP + BH - 8.0, 8.5, col);
            }
            black_hits.push((kx, TOP, BW, BH, HitKind::Key(n)));
        }
        // black keys sit on top, so they're hit-tested first
        for (hx, hy, hw, hh, k) in black_hits.into_iter().chain(white_hits) {
            hit(hx, hy, hw, hh, k);
        }
        (c.img, hits)
    }
}

/// Shorten `text` with "…" to fit `w` design units at 12 px.
fn fit(c: &Canvas, text: &str, w: f32) -> String {
    if w <= 0.0 {
        return String::new();
    }
    if c.width(Face::Regular, text, 12.0) <= w {
        return text.to_string();
    }
    let mut t: Vec<char> = text.chars().collect();
    while !t.is_empty() {
        t.pop();
        let s: String = t.iter().collect::<String>() + "\u{2026}";
        if c.width(Face::Regular, &s, 12.0) <= w {
            return s;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes() {
        assert_eq!(parse_note("C4"), Some(60));
        assert_eq!(parse_note("a4"), Some(69));
        assert_eq!(parse_note("F#3"), Some(54));
        assert_eq!(parse_note("Bb4"), Some(70));
        assert_eq!(parse_note("bb"), Some(70));
        assert_eq!(parse_note("E"), Some(64));
        assert_eq!(parse_note("H4"), None);
        assert_eq!(parse_note("C9"), None);
        assert_eq!(note_name(61), "C#4");
    }

    #[test]
    fn sheet() {
        let s = parse_sheet("title: Test\ntempo 120\n# comment\nC4 D4:2 | E4+G4:1/2 R -:0.5 # tail\n", "x").unwrap();
        assert_eq!(s.title, "Test");
        assert_eq!(s.bpm, 120.0);
        let got: Vec<(Vec<u8>, f32)> = s.steps.iter().map(|st| (st.notes.clone(), st.beats)).collect();
        assert_eq!(got, vec![(vec![60], 1.0), (vec![62], 2.0), (vec![64, 67], 0.5), (vec![], 1.0), (vec![], 0.5)]);
        assert!(parse_sheet("C4 X9", "x").unwrap_err().contains("line 1"));
        assert!(parse_sheet("# nothing", "x").is_err());
    }

    fn piano_with(sheet: &str) -> Piano {
        let mut p = Piano::new();
        p.open = true;
        p.sheet = Some(parse_sheet(sheet, "t").unwrap());
        p
    }

    fn tap(p: &mut Piano, n: u8) {
        p.press(n);
        p.mouse_up();
    }

    #[test]
    fn wait_mode_waits_for_the_right_keys() {
        let mut p = piano_with("C4 D4+E4 R F4");
        p.looped = false;
        p.toggle_wait();
        p.toggle_play();
        assert_eq!(p.mark_of(60), Some(Mark::Hint));
        tap(&mut p, 62); // wrong: stays on C4
        assert_eq!(p.wait.as_ref().unwrap().idx, 0);
        assert_eq!(p.mark_of(62), Some(Mark::Wrong));
        tap(&mut p, 60); // right: on to the chord
        assert_eq!(p.wait.as_ref().unwrap().idx, 1);
        assert_eq!((p.mark_of(62), p.mark_of(64)), (Some(Mark::Hint), Some(Mark::Hint)));
        tap(&mut p, 64); // half the chord: still waiting
        assert_eq!(p.wait.as_ref().unwrap().idx, 1);
        tap(&mut p, 62); // whole chord: skips the rest, on to F4
        assert_eq!(p.wait.as_ref().unwrap().idx, 3);
        assert_eq!(p.mark_of(65), Some(Mark::Hint));
        tap(&mut p, 65); // end of the song
        assert!(p.wait.is_none() && p.status.contains("Well done"));
    }

    #[test]
    fn wait_mode_loops() {
        let mut p = piano_with("C4 D4");
        p.toggle_wait();
        p.toggle_play();
        tap(&mut p, 60);
        tap(&mut p, 62);
        let w = p.wait.as_ref().unwrap();
        assert_eq!((w.idx, w.round), (0, 2));
    }

    #[test]
    fn ear_training_scores_answers() {
        let mut p = piano_with("C4");
        p.toggle_ear();
        let target = p.quiz.as_ref().unwrap().target;
        assert!(level_notes(0).contains(&target));
        tap(&mut p, target);
        let q = p.quiz.as_ref().unwrap();
        assert!(q.answered && q.right && (q.score, q.total, q.streak) == (1, 1, 1));
        assert_eq!(p.mark_of(target), Some(Mark::Right));
        // next question, answered wrong: your key red, the right one green
        p.new_question();
        let target = p.quiz.as_ref().unwrap().target;
        let wrong = if target == 60 { 62 } else { 60 };
        tap(&mut p, wrong);
        let q = p.quiz.as_ref().unwrap();
        assert!(!q.right && (q.score, q.total, q.streak, q.best) == (1, 2, 0, 1));
        assert_eq!((p.mark_of(wrong), p.mark_of(target)), (Some(Mark::Wrong), Some(Mark::Right)));
        // levels only ask about keys on the keyboard, and never the same note twice in a row
        p.low = 60;
        p.high = 72;
        assert!(p.quiz_notes(4).iter().all(|n| (60..=72).contains(n)));
        let mut q = Quiz { level: 0, refer: true, target: 60, answered: false, right: false, score: 0, total: 0, streak: 0, best: 0, next_at: None, rng: 7 };
        for _ in 0..50 {
            let n = q.pick(&[60, 62, 64]);
            assert_ne!(n, q.target);
            q.target = n;
        }
    }

    #[test]
    fn example_sheets_parse() {
        // found upwards, so it works from the engine and from the settings app (which borrows this file)
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().flat_map(|a| [a.join("sheets"), a.join("crates/desktop/sheets")]).find(|p| p.is_dir()).expect("the sheets folder");
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            let t = std::fs::read_to_string(&p).unwrap();
            parse_sheet(&t, "x").unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        }
    }
}
