//! rwall Piano widget: playable keyboard with real piano sound, sheet auto-play,
//! Wait mode (waits for you to play each key), and ear training.
//! Uses only the rwall widget interface (widgets/README.md, api 5).

#[link(wasm_import_module = "rwall")]
extern "C" {
    fn size(w: f32, h: f32);
    fn rect(x: f32, y: f32, w: f32, h: f32, radius: f32, rgba: u32);
    fn text(ptr: *const u8, len: usize, x: f32, y: f32, px: f32, rgba: u32, align: i32, weight: i32);
    fn text_width(ptr: *const u8, len: usize, px: f32, weight: i32) -> f32;
    fn utc_ms() -> f64;
    fn setting(key: *const u8, len: usize, out: *mut u8, cap: usize) -> i32;
    fn note_on(midi: i32, volume: f32);
    fn note_off(midi: i32);
    fn audio_stop();
    fn pick_text_file() -> i32;
    fn picked_file(out: *mut u8, cap: usize, name: *mut u8, name_cap: usize) -> i32;
}

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const SOLFEGE: [&str; 12] = ["Do", "Do#", "Re", "Re#", "Mi", "Fa", "Fa#", "Sol", "Sol#", "La", "La#", "Si"];
const SPEEDS: [f32; 4] = [1.0, 0.75, 0.5, 0.25];
const LEVELS: [&str; 5] = ["C D E", "C to G", "C major", "+ sharps", "2 octaves"];

const WHITE: u32 = 0xFFFF_FFF2;
const DIM: u32 = 0xFFFF_FF9E;
const WARM: u32 = 0xFFDB_80FF;
const CARD_PILL: u32 = 0x0F12_1A9E;
const CARD_OPEN: u32 = 0x0F12_1AB8;
const CHIP_OFF: u32 = 0xFFFF_FF17;
const CHIP_ON: u32 = 0xFFDB_8052;
const CLOSE_BG: u32 = 0xFFFF_FF1A;
const ERR_COL: u32 = 0xFF9E_8CF2;
const GOOD_COL: u32 = 0x8CF2_99FF;

const WK: f32 = 30.0;
const KH: f32 = 132.0;
const BW: f32 = 18.0;
const BH: f32 = 84.0;
const PAD: f32 = 16.0;
const TOP: f32 = 74.0;

fn note_name(n: u8) -> String {
    format!("{}{}", NAMES[n as usize % 12], n as i32 / 12 - 1)
}

fn is_black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

fn parse_note(s: &str) -> Option<u8> {
    let b = s.trim().as_bytes();
    let base: i32 = match b.first()?.to_ascii_uppercase() {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let mut i = 1;
    let mut acc = 0i32;
    while let Some(&c) = b.get(i) {
        match c {
            b'#' | b's' | b'S' => acc += 1,
            b'b' => acc -= 1,
            _ => break,
        }
        i += 1;
    }
    let rest = core::str::from_utf8(&b[i..]).ok()?;
    let oct: i32 = if rest.is_empty() { 4 } else { rest.parse().ok()? };
    let midi = (oct + 1) * 12 + base + acc;
    (21..=108).contains(&midi).then_some(midi as u8)
}

fn parse_beats(s: &str) -> Option<f32> {
    let b = match s.split_once('/') {
        Some((a, b)) => a.trim().parse::<f32>().ok()? / b.trim().parse::<f32>().ok()?,
        None => s.trim().parse().ok()?,
    };
    (b > 0.0 && b <= 64.0).then_some(b)
}

struct Step {
    notes: Vec<u8>,
    beats: f32,
}

struct Sheet {
    title: String,
    bpm: f32,
    steps: Vec<Step>,
}

fn parse_sheet(text: &str, default_title: &str) -> Result<Sheet, String> {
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
            sheet.bpm = v.parse::<f32>().map_err(|_| format!("line {}: tempo needs a number", i + 1))?.clamp(20.0, 400.0);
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
                    .map(|n| parse_note(n).ok_or_else(|| format!("line {}: '{n}' is not a note", i + 1)))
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

fn level_notes(level: usize) -> Vec<u8> {
    match level {
        0 => vec![60, 62, 64],
        1 => vec![60, 62, 64, 65, 67],
        2 => vec![60, 62, 64, 65, 67, 69, 71, 72],
        3 => (60..=72).collect(),
        _ => (48..=72).collect(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum HitKind {
    Toggle,
    Key(u8),
    Open,
    Play,
    Speed,
    Names,
    Loop,
    Wait,
    Ear,
    Level,
    Refer,
    Replay,
}

#[derive(Clone, Copy)]
struct HitRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    kind: HitKind,
}

impl HitRect {
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Hint,
    Right,
    Wrong,
}

struct Quiz {
    level: usize,
    refer: bool,
    target: u8,
    answered: bool,
    right: bool,
    score: u32,
    total: u32,
    streak: u32,
    best: u32,
    next_at: Option<f64>,
    rng: u64,
}

impl Quiz {
    fn pick(&mut self, notes: &[u8]) -> u8 {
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

struct WaitState {
    idx: usize,
    got: Vec<u8>,
    round: u32,
}

struct Playback {
    idx: usize,
    next: f64,
    off: f64,
    sounding: Vec<u8>,
    round: u32,
}

struct Piano {
    open: bool,
    cfg_open: Option<bool>,
    names: bool,
    looped: bool,
    speed: usize,
    low: u8,
    high: u8,
    volume: f32,
    sheet: Option<Sheet>,
    play: Option<Playback>,
    lit: [u8; 128],
    last: Vec<u8>,
    mouse: Option<u8>,
    picking: bool,
    status: String,
    status_err: bool,
    wait_mode: bool,
    wait: Option<WaitState>,
    quiz: Option<Quiz>,
    marks: Vec<(u8, Mark, Option<f64>)>,
    sched: Vec<(f64, u8, bool)>,
    hits: Vec<HitRect>,
    panel_w: f32,
}

static mut PIANO: Option<Piano> = None;

fn piano() -> &'static mut Piano {
    unsafe {
        let ptr = core::ptr::addr_of_mut!(PIANO);
        if (*ptr).is_none() {
            *ptr = Some(Piano::new());
        }
        (*ptr).as_mut().unwrap()
    }
}

fn now_ms() -> f64 {
    unsafe { utc_ms() }
}

fn get_setting(key: &str) -> Option<String> {
    let mut buf = [0u8; 128];
    let n = unsafe { setting(key.as_ptr(), key.len(), buf.as_mut_ptr(), buf.len()) };
    if n < 0 {
        return None;
    }
    let len = (n as usize).min(buf.len());
    Some(String::from_utf8_lossy(&buf[..len]).into_owned())
}

fn draw_text(s: &str, x: f32, y: f32, px: f32, rgba: u32, align: i32, weight: i32) {
    if !s.is_empty() {
        unsafe { text(s.as_ptr(), s.len(), x, y, px, rgba, align, weight) };
    }
}

fn measure(s: &str, px: f32, weight: i32) -> f32 {
    if s.is_empty() {
        return 0.0;
    }
    unsafe { text_width(s.as_ptr(), s.len(), px, weight) }
}

fn fit(s: &str, px: f32, max_w: f32) -> String {
    if measure(s, px, 0) <= max_w {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        out.push(ch);
        if measure(&format!("{out}\u{2026}"), px, 0) > max_w {
            out.pop();
            break;
        }
    }
    out.push('\u{2026}');
    out
}

impl Piano {
    fn new() -> Self {
        Self {
            open: false,
            cfg_open: None,
            names: true,
            looped: true,
            speed: 0,
            low: 48,
            high: 84,
            volume: 1.0,
            sheet: None,
            play: None,
            lit: [0; 128],
            last: Vec::new(),
            mouse: None,
            picking: false,
            status: String::new(),
            status_err: false,
            wait_mode: false,
            wait: None,
            quiz: None,
            marks: Vec::new(),
            sched: Vec::new(),
            hits: Vec::new(),
            panel_w: 104.0,
        }
    }

    fn sync_settings(&mut self) {
        let mut low = get_setting("low").and_then(|s| parse_note(&s)).unwrap_or(48).clamp(21, 96);
        if is_black(low) {
            low -= 1;
        }
        let mut high = get_setting("high").and_then(|s| parse_note(&s)).unwrap_or(84).clamp(low + 12, 108);
        if is_black(high) {
            high += 1;
        }
        let vol = get_setting("volume")
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        self.low = low;
        self.high = high;
        self.volume = vol;

        let open_cfg = matches!(get_setting("open").as_deref(), Some("true"));
        if self.cfg_open != Some(open_cfg) {
            self.cfg_open = Some(open_cfg);
            self.set_open(open_cfg);
        }
    }

    fn set_open(&mut self, open: bool) {
        if open == self.open {
            return;
        }
        self.open = open;
        if !open {
            self.stop();
            self.mouse_up();
            self.quiz = None;
            self.sched.clear();
            self.marks.clear();
            unsafe { audio_stop() };
        }
    }

    fn set_status(&mut self, msg: impl Into<String>, err: bool) {
        self.status = msg.into();
        self.status_err = err;
    }

    fn fire_note_on(&mut self, n: u8) {
        unsafe { note_on(n as i32, self.volume) };
        self.lit[n as usize] = self.lit[n as usize].saturating_add(1);
    }

    fn fire_note_off(&mut self, n: u8) {
        unsafe { note_off(n as i32) };
        self.lit[n as usize] = self.lit[n as usize].saturating_sub(1);
    }

    fn sound_only(&self, n: u8, on: bool) {
        unsafe {
            if on {
                note_on(n as i32, self.volume);
            } else {
                note_off(n as i32);
            }
        }
    }

    fn schedule(&mut self, at_ms: f64, n: u8, secs: f64) {
        self.sched.push((at_ms, n, true));
        self.sched.push((at_ms + secs * 1000.0, n, false));
    }

    fn mark(&mut self, n: u8, m: Mark, secs: Option<f64>) {
        self.marks.retain(|(k, _, _)| *k != n);
        self.marks.push((n, m, secs.map(|s| now_ms() + s * 1000.0)));
    }

    fn clear_marks(&mut self, m: Mark) {
        self.marks.retain(|(_, k, _)| *k != m);
    }

    fn mark_of(&self, n: u8) -> Option<Mark> {
        [Mark::Wrong, Mark::Right, Mark::Hint]
            .into_iter()
            .find(|m| self.marks.iter().any(|(k, mk, _)| *k == n && mk == m))
    }

    fn press(&mut self, n: u8) {
        if self.mouse == Some(n) {
            return;
        }
        self.mouse_up();
        self.mouse = Some(n);
        self.last = vec![n];
        self.fire_note_on(n);
        if self.quiz.as_ref().is_some_and(|q| !q.answered) {
            self.answer(n);
        } else if self.wait.is_some() {
            self.wait_press(n);
        }
    }

    fn mouse_up(&mut self) {
        if let Some(n) = self.mouse.take() {
            self.fire_note_off(n);
        }
    }

    // ---------------- ear training ----------------

    fn toggle_ear(&mut self) {
        if self.quiz.take().is_some() {
            self.sched.clear();
            self.marks.clear();
            self.set_status("", false);
            return;
        }
        self.stop();
        let seed = (now_ms().to_bits()) | 1;
        self.quiz = Some(Quiz {
            level: 0,
            refer: true,
            target: 0,
            answered: false,
            right: false,
            score: 0,
            total: 0,
            streak: 0,
            best: 0,
            next_at: None,
            rng: seed,
        });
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

    fn play_question(&mut self) {
        let Some((target, refer)) = self.quiz.as_ref().map(|q| (q.target, q.refer)) else { return };
        let t = now_ms() + 150.0;
        if refer {
            self.schedule(t, 60, 0.7);
            self.schedule(t + 1000.0, target, 1.2);
        } else {
            self.schedule(t, target, 1.2);
        }
    }

    fn replay(&mut self) {
        self.sched.clear();
        self.play_question();
    }

    fn cycle_level(&mut self) {
        if let Some(q) = self.quiz.as_mut() {
            q.level = (q.level + 1) % LEVELS.len();
            q.streak = 0;
        }
        self.new_question();
    }

    fn toggle_refer(&mut self) {
        if let Some(q) = self.quiz.as_mut() {
            q.refer = !q.refer;
        }
    }

    fn answer(&mut self, n: u8) {
        let Some(q) = self.quiz.as_mut() else { return };
        let target = q.target;
        q.answered = true;
        q.total += 1;
        q.right = n == target;
        let now = now_ms();
        if q.right {
            q.score += 1;
            q.streak += 1;
            q.best = q.best.max(q.streak);
            q.next_at = Some(now + 1500.0);
        } else {
            q.streak = 0;
            q.next_at = Some(now + 3000.0);
        }
        let right = q.right;
        self.sched.clear();
        if right {
            self.mark(n, Mark::Right, None);
        } else {
            self.mark(n, Mark::Wrong, None);
            self.mark(target, Mark::Right, None);
            self.schedule(now + 700.0, target, 1.1);
        }
    }

    // ---------------- wait mode ----------------

    fn toggle_wait(&mut self) {
        self.wait_mode = !self.wait_mode;
        if !self.wait_mode && self.wait.is_some() {
            self.stop();
        }
    }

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
        self.marks.retain(|(k, m, _)| !(*m == Mark::Wrong && notes.contains(k)));
        for n in notes.into_iter().filter(|n| !got.contains(n)) {
            self.marks.push((n, Mark::Hint, None));
        }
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

    // ---------------- sheets & playback ----------------

    fn choose_file(&mut self) {
        if self.picking {
            return;
        }
        if unsafe { pick_text_file() } == 1 {
            self.picking = true;
            self.set_status("Choosing a sheet\u{2026}", false);
        }
    }

    fn poll_picked_file(&mut self) {
        if !self.picking {
            return;
        }
        let mut body = vec![0u8; 65536];
        let mut name = [0u8; 128];
        let n = unsafe { picked_file(body.as_mut_ptr(), body.len(), name.as_mut_ptr(), name.len()) };
        if n < 0 {
            return; // dialog still open
        }
        self.picking = false;
        if n == 0 {
            self.set_status("", false);
            return;
        }
        let title_len = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        let title = String::from_utf8_lossy(&name[..title_len]).into_owned();
        let title = if title.is_empty() { "Sheet".into() } else { title };
        let text = String::from_utf8_lossy(&body[..(n as usize).min(body.len())]).into_owned();
        self.stop();
        match parse_sheet(&text, &title) {
            Ok(sheet) => {
                self.sheet = Some(sheet);
                self.set_status("", false);
            }
            Err(e) => self.set_status(format!("{title}: {e}"), true),
        }
    }

    fn toggle_play(&mut self) {
        if self.play.is_some() || self.wait.is_some() {
            self.stop();
        } else if self.sheet.is_none() {
            self.choose_file();
        } else if self.wait_mode {
            self.start_wait();
        } else {
            let now = now_ms();
            self.play = Some(Playback { idx: 0, next: now, off: now, sounding: Vec::new(), round: 1 });
            self.set_status("", false);
        }
    }

    fn stop(&mut self) {
        if let Some(p) = self.play.take() {
            for n in p.sounding {
                self.fire_note_off(n);
            }
        }
        if self.wait.take().is_some() {
            self.clear_marks(Mark::Hint);
        }
    }

    /// Advance scheduled events (auto-play, ear training, mark timeouts); return ms until next wake (0 = idle).
    fn tick(&mut self) -> i32 {
        self.poll_picked_file();
        let now = now_ms();

        // Scheduled quiz sounds
        if self.sched.iter().any(|e| e.0 <= now) {
            let (due, later): (Vec<_>, Vec<_>) = self.sched.drain(..).partition(|e| e.0 <= now);
            self.sched = later;
            for (_, n, on) in due {
                self.sound_only(n, on);
            }
        }

        // Expiring key marks
        if self.marks.iter().any(|m| m.2.is_some_and(|t| t <= now)) {
            self.marks.retain(|m| m.2.is_none_or(|t| t > now));
        }

        // Quiz auto-advance
        if self.quiz.as_ref().and_then(|q| q.next_at).is_some_and(|t| t <= now) {
            self.new_question();
        }

        // Sheet playback
        if let Some(p) = self.play.as_mut() {
            if now >= p.off && !p.sounding.is_empty() {
                let notes = core::mem::take(&mut p.sounding);
                for n in notes {
                    self.fire_note_off(n);
                }
            }
        }
        let step_due = self.play.as_ref().is_some_and(|p| now >= p.next);
        if step_due {
            let speed = SPEEDS[self.speed] as f64;
            let looped = self.looped;
            let action = match (self.play.as_mut(), self.sheet.as_ref()) {
                (Some(p), Some(sheet)) => match sheet.steps.get(p.idx) {
                    Some(step) => {
                        let dur = (step.beats as f64) * 60_000.0 / (sheet.bpm as f64) / speed;
                        let start = if now - p.next > 100.0 { now } else { p.next };
                        p.next = start + dur;
                        p.off = start + dur * 0.9;
                        p.idx += 1;
                        let notes = step.notes.clone();
                        p.sounding = notes.clone();
                        Some(notes)
                    }
                    None if looped => {
                        p.idx = 0;
                        p.round += 1;
                        p.next = now + 60_000.0 / (sheet.bpm as f64) / speed;
                        Some(Vec::new())
                    }
                    None => None,
                },
                _ => None,
            };
            match action {
                Some(notes) => {
                    if !notes.is_empty() {
                        self.last = notes.clone();
                        for n in notes {
                            self.fire_note_on(n);
                        }
                    }
                }
                None => {
                    self.stop();
                    self.set_status("Finished \u{2014} press Play to hear it again", false);
                }
            }
        }

        // Compute earliest upcoming deadline
        let mut soonest: Option<f64> = None;
        let mut consider = |t: f64| {
            let rem = (t - now).max(16.0);
            soonest = Some(match soonest {
                Some(s) => s.min(rem),
                None => rem,
            });
        };
        for &(t, _, _) in &self.sched {
            consider(t);
        }
        for &(_, _, t) in &self.marks {
            if let Some(t) = t {
                consider(t);
            }
        }
        if let Some(t) = self.quiz.as_ref().and_then(|q| q.next_at) {
            consider(t);
        }
        if let Some(p) = &self.play {
            consider(p.next);
            if !p.sounding.is_empty() {
                consider(p.off);
            }
        }
        if self.picking {
            return 100;
        }
        soonest.map_or(0, |ms| ms.ceil().clamp(16.0, 60_000.0) as i32)
    }

    fn draw_all(&mut self) -> i32 {
        self.sync_settings();
        let next_ms = self.tick();
        self.hits.clear();

        if !self.open {
            let (w, h) = (104.0, 34.0);
            self.panel_w = w;
            unsafe {
                size(w, h);
                rect(0.0, 0.0, w, h, h / 2.0, CARD_PILL);
            }
            draw_text("\u{266A} Piano", w / 2.0, 22.5, 13.0, WHITE, 1, 1);
            self.hits.push(HitRect { x: 0.0, y: 0.0, w, h, kind: HitKind::Toggle });
            return next_ms;
        }

        let whites: Vec<u8> = (self.low..=self.high).filter(|n| !is_black(*n)).collect();
        let kw = whites.len() as f32 * WK;
        let w = (kw + 2.0 * PAD).max(640.0);
        let h = TOP + KH + PAD;
        self.panel_w = w;

        unsafe {
            size(w, h);
            rect(0.0, 0.0, w, h, 16.0, CARD_OPEN);
        }

        // ---- header row 1: title, chips, close ----
        draw_text("\u{266A} Piano", PAD, 31.0, 15.0, WHITE, 0, 1);
        let mut x = PAD + measure("\u{266A} Piano", 15.0, 1) + 14.0;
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
                ("Open sheet\u{2026}", self.picking, HitKind::Open),
                (if playing { "\u{25A0} Stop" } else { "\u{25B6} Play" }, playing, HitKind::Play),
                ("Wait", self.wait_mode, HitKind::Wait),
                (&speed, self.speed != 0, HitKind::Speed),
                ("\u{21BB} Loop", self.looped, HitKind::Loop),
                ("Names", self.names, HitKind::Names),
                ("Ear", false, HitKind::Ear),
            ],
        };
        for (label, active, kind) in chips {
            let cw = measure(label, 12.0, 0) + 22.0;
            let bg = if active { CHIP_ON } else { CHIP_OFF };
            unsafe { rect(x, 13.0, cw, 24.0, 12.0, bg) };
            draw_text(label, x + cw / 2.0, 29.5, 12.0, if active { WHITE } else { DIM }, 1, if active { 1 } else { 0 });
            self.hits.push(HitRect { x, y: 13.0, w: cw, h: 24.0, kind });
            x += cw + 6.0;
        }
        // Collapse button
        let (cx0, cy0, cs) = (w - 30.0, 15.0, 20.0);
        unsafe {
            rect(cx0, cy0, cs, cs, cs / 2.0, CLOSE_BG);
            rect(cx0 + 6.0, cy0 + cs / 2.0 - 0.75, cs - 12.0, 1.5, 0.75, DIM);
        }
        self.hits.push(HitRect { x: cx0 - 4.0, y: 0.0, w: cs + 10.0, h: 44.0, kind: HitKind::Toggle });

        // ---- header row 2 ----
        const ROW2: f32 = 58.0;
        let names = self.names && self.quiz.as_ref().is_none_or(|q| q.answered);
        let right = w - PAD;
        if let Some(q) = &self.quiz {
            let score = format!("{}/{}  \u{00B7}  streak {}  \u{00B7}  best {}", q.score, q.total, q.streak, q.best);
            let sw = measure(&score, 13.0, 1);
            draw_text(&score, right, ROW2, 13.0, WARM, 2, 1);
            let name = |n: u8| format!("{} \u{00B7} {}", note_name(n), SOLFEGE[n as usize % 12]);
            let (msg, col): (String, u32) = if !q.answered {
                ((if q.refer { "First C, then the mystery note. Which key is it?" } else { "Which key is this note?" }).into(), WHITE)
            } else if q.right {
                (format!("\u{2713} Yes! {}", name(q.target)), GOOD_COL)
            } else {
                (format!("\u{2717} That was {}, listen again", name(q.target)), ERR_COL)
            };
            let fitted = fit(&msg, 12.0, right - sw - 16.0 - PAD);
            draw_text(&fitted, PAD, ROW2, 12.0, col, 0, 0);
        } else {
            let now_txt = match (self.last.is_empty(), names) {
                (true, _) => String::new(),
                (false, false) => "?".into(),
                (false, true) if self.last.len() == 1 => format!("{} \u{00B7} {}", note_name(self.last[0]), SOLFEGE[self.last[0] as usize % 12]),
                (false, true) => self.last.iter().map(|n| note_name(*n)).collect::<Vec<_>>().join(" "),
            };
            let now_w = measure(&now_txt, 15.0, 1);
            draw_text(&now_txt, right, ROW2, 15.0, WARM, 2, 1);

            let (info, col): (String, u32) = if !self.status.is_empty() {
                (self.status.clone(), if self.status_err { ERR_COL } else { DIM })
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
            let fitted = fit(&info, 12.0, right - now_w - 16.0 - PAD);
            draw_text(&fitted, PAD, ROW2, 12.0, col, 0, 0);
        }

        // ---- keys ----
        let x0 = ((w - kw) / 2.0).round();
        let mut black_hits = Vec::new();
        let mut white_hits = Vec::new();
        for (i, &n) in whites.iter().enumerate() {
            let kx = x0 + i as f32 * WK;
            let lit = self.lit[n as usize] > 0;
            let fill = match self.mark_of(n) {
                Some(Mark::Wrong) => 0xF273_66FF,
                Some(Mark::Right) => 0x73D9_80FF,
                Some(Mark::Hint) if !lit => 0x80B8_FFFF,
                _ if lit => 0xFFC7_61FF,
                _ => 0xF2F2_EDF7,
            };
            let lit = lit || self.mark_of(n).is_some();
            unsafe { rect(kx + 1.0, TOP, WK - 2.0, KH, 4.0, fill) };
            if n == 60 {
                unsafe { rect(kx + WK / 2.0 - 2.5, TOP + KH - 34.0, 5.0, 5.0, 2.5, 0x4073_F2D9) };
            }
            if names {
                let (weight, lbl) = if n % 12 == 0 { (1, note_name(n)) } else { (0, NAMES[n as usize % 12].to_string()) };
                let col = if lit { 0x5929_00F2 } else { 0x1A1A_2499 };
                draw_text(&lbl, kx + WK / 2.0, TOP + KH - 10.0, 11.0, col, 1, weight);
            }
            white_hits.push(HitRect { x: kx, y: TOP, w: WK, h: KH, kind: HitKind::Key(n) });
        }
        for n in self.low + 1..=self.high {
            if !is_black(n) {
                continue;
            }
            let Some(i) = whites.iter().position(|&wn| wn == n - 1) else { continue };
            let kx = x0 + (i + 1) as f32 * WK - BW / 2.0;
            let lit = self.lit[n as usize] > 0;
            let fill = match self.mark_of(n) {
                Some(Mark::Wrong) => 0xD94D_42FF,
                Some(Mark::Right) => 0x40B3_59FF,
                Some(Mark::Hint) if !lit => 0x4D85_F2FF,
                _ if lit => 0xFF9E_38FF,
                _ => 0x1212_17FA,
            };
            let lit = lit || self.mark_of(n).is_some();
            unsafe { rect(kx, TOP, BW, BH, 3.0, fill) };
            if names {
                let col = if lit { 0x401A_00F2 } else { 0xFFFF_FF8C };
                draw_text(NAMES[n as usize % 12], kx + BW / 2.0, TOP + BH - 8.0, 8.5, col, 1, 0);
            }
            black_hits.push(HitRect { x: kx, y: TOP, w: BW, h: BH, kind: HitKind::Key(n) });
        }
        // Black keys hit-tested before white keys
        self.hits.extend(black_hits);
        self.hits.extend(white_hits);
        next_ms
    }

    fn hit_at(&self, x: f32, y: f32) -> Option<HitKind> {
        self.hits.iter().find(|h| h.contains(x, y)).map(|h| h.kind)
    }
}

#[no_mangle]
pub extern "C" fn draw() -> i32 {
    piano().draw_all()
}

#[no_mangle]
pub extern "C" fn hit(x: f32, y: f32) -> i32 {
    let p = piano();
    if !p.open {
        // Click pill to open
        return 2;
    }
    match p.hit_at(x, y) {
        Some(HitKind::Key(_)) => 4, // Pointer capture (hold & slide across keys)
        Some(_) => 2,               // Button click
        None if y < TOP => 1,       // Drag empty header area to move the piano anywhere
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn click(x: f32, y: f32) {
    let p = piano();
    let Some(kind) = p.hit_at(x, y) else { return };
    match kind {
        HitKind::Toggle => p.set_open(!p.open),
        HitKind::Open => p.choose_file(),
        HitKind::Play => p.toggle_play(),
        HitKind::Speed => p.speed = (p.speed + 1) % SPEEDS.len(),
        HitKind::Names => p.names = !p.names,
        HitKind::Loop => p.looped = !p.looped,
        HitKind::Wait => p.toggle_wait(),
        HitKind::Ear => p.toggle_ear(),
        HitKind::Level => p.cycle_level(),
        HitKind::Refer => p.toggle_refer(),
        HitKind::Replay => p.replay(),
        HitKind::Key(n) => p.press(n),
    }
}

#[no_mangle]
pub extern "C" fn pointer(kind: i32, x: f32, y: f32) {
    let p = piano();
    match kind {
        0 | 1 => {
            if let Some(HitKind::Key(n)) = p.hit_at(x, y) {
                p.press(n);
            }
        }
        _ => p.mouse_up(),
    }
}

#[no_mangle]
pub extern "C" fn toggle() {
    let p = piano();
    p.set_open(!p.open);
}
