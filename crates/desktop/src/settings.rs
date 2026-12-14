//! Settings window (`rwall.exe --settings`). It edits wallpaper.toml with every option,
//! keeping the file's comments, and saves a moment after each change. The running wallpaper
//! reloads the file within a second, so you see each change on the desktop right away.
use crate::doc::*;
use crate::{config, desktop, grade};
use eframe::egui;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use toml_edit::DocumentMut;

/// `page`: open on this page ("pictures", "weather", ...; matched against the page names).
pub fn run(cfg_path: PathBuf, page: Option<&str>) -> Result<(), String> {
    let text = std::fs::read_to_string(&cfg_path).map_err(|e| format!("read {}: {e}", cfg_path.display()))?;
    let doc: DocumentMut = text.parse().map_err(|e| format!("{}: {e}", cfg_path.display()))?;
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("rwall settings")
            .with_inner_size([820.0, 680.0])
            .with_min_inner_size([620.0, 420.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let mut app = App::new(cfg_path, doc);
    if let Some(want) = page.map(str::to_ascii_lowercase) {
        // "weather" -> Weather, "looks" -> Weather looks
        let name_of = |n: &str| n.to_ascii_lowercase();
        let hit = PAGES.iter().find(|(_, n)| name_of(n).starts_with(&want)).or_else(|| PAGES.iter().find(|(_, n)| name_of(n).contains(&want)));
        if let Some((p, _)) = hit {
            app.page = *p;
        }
    }
    eframe::run_native("rwall settings", opts, Box::new(|_| Ok(Box::new(app)))).map_err(|e| e.to_string())
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Wallpaper,
    Pictures,
    Effects,
    Weather,
    Looks,
    Light,
    BadWeather,
    Widget,
    Notes,
    Piano,
    Sound,
    Performance,
}

const PAGES: [(Page, &str); 12] = [
    (Page::Wallpaper, "Wallpaper"),
    (Page::Pictures, "Pictures"),
    (Page::Effects, "Effects"),
    (Page::Weather, "Weather"),
    (Page::Looks, "Weather looks"),
    (Page::Light, "Light & colour"),
    (Page::BadWeather, "Bad weather"),
    (Page::Widget, "Weather widget"),
    (Page::Notes, "Notes"),
    (Page::Piano, "Piano"),
    (Page::Sound, "Sound"),
    (Page::Performance, "Performance"),
];

struct App {
    path: PathBuf,
    doc: DocumentMut,
    mtime: Option<SystemTime>,
    page: Page,
    /// when the last unsaved change happened (saved ~0.4 s later)
    changed_at: Option<Instant>,
    status: String,
    thumbs: HashMap<PathBuf, Option<egui::TextureHandle>>,
    /// where the sky ends in a picture, per file (for the horizon slider)
    horizons: HashMap<PathBuf, f32>,
    running: bool,
    startup: bool,
    checked: Instant,
    /// effective [effects] before overrides: Effects defaults + the chosen preset
    base_fx: toml::Table,
    /// "Reset all settings" was clicked once: waiting for Yes / Cancel
    confirm_reset: bool,
    /// a reset happened in this window, so its backup can be put back
    can_undo_reset: bool,
    /// which weather the Weather looks page is editing (index into LOOKS)
    looks_sel: usize,
    /// Pictures page: renaming the shown scene (the name being typed), or asked to delete it
    rename: Option<String>,
    confirm_delete: bool,
}

impl App {
    fn new(path: PathBuf, doc: DocumentMut) -> Self {
        let mut a = Self {
            mtime: std::fs::metadata(&path).and_then(|m| m.modified()).ok(),
            path,
            doc,
            page: Page::Wallpaper,
            changed_at: None,
            status: String::new(),
            thumbs: HashMap::new(),
            horizons: HashMap::new(),
            running: desktop::is_running(),
            startup: desktop::startup_enabled(),
            checked: Instant::now(),
            base_fx: toml::Table::new(),
            confirm_reset: false,
            can_undo_reset: false,
            looks_sel: 2,
            rename: None,
            confirm_delete: false,
        };
        a.refresh_base();
        a
    }

    fn refresh_base(&mut self) {
        let root: toml::Table = self.doc.to_string().parse().unwrap_or_default();
        let mut base = toml::Table::try_from(config::Effects::default()).unwrap_or_default();
        if let Some(p) = root.get("preset").and_then(|v| v.as_str()).and_then(|n| config::find_preset(&root, n)) {
            for (k, v) in p {
                base.insert(k, v);
            }
        }
        self.base_fx = base;
    }

    fn save(&mut self) {
        match std::fs::write(&self.path, self.doc.to_string()) {
            Ok(()) => {
                self.mtime = std::fs::metadata(&self.path).and_then(|m| m.modified()).ok();
                self.status = format!("Saved \u{2014} the wallpaper updates within a second");
            }
            Err(e) => self.status = format!("Could not save: {e}"),
        }
    }

    /// Picked up edits made to the file elsewhere (while we have nothing unsaved).
    fn reload_if_edited(&mut self) {
        let m = std::fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if m != self.mtime && self.changed_at.is_none() {
            if let Ok(doc) = std::fs::read_to_string(&self.path).map_err(|e| e.to_string()).and_then(|t| t.parse::<DocumentMut>().map_err(|e| e.to_string())) {
                self.doc = doc;
                self.refresh_base();
                self.status = "Reloaded: the file was changed outside settings".into();
            }
            self.mtime = m;
        }
    }

    /// Where the sky ends in this picture (sky::horizon), remembered per file.
    fn auto_horizon(&mut self, path: &Path) -> f32 {
        let full = self.resolve(path);
        let path = full.as_path();
        if let Some(h) = self.horizons.get(path) {
            return *h;
        }
        let h = crate::video::open_any(path).map_or(0.0, |img| {
            let img = img.resize(960, 960, image::imageops::FilterType::Triangle).to_rgba8();
            crate::sky::horizon(&crate::sky::mask(&img))
        });
        self.horizons.insert(path.to_path_buf(), h);
        h
    }

    /// Relative picture paths are next to the settings file, as the wallpaper reads them.
    fn resolve(&self, path: &Path) -> PathBuf {
        match self.path.parent() {
            Some(dir) if path.is_relative() => dir.join(path),
            _ => path.to_path_buf(),
        }
    }

    fn thumb(&mut self, ctx: &egui::Context, path: &Path) -> Option<egui::TextureHandle> {
        let full = self.resolve(path);
        let path = full.as_path();
        if let Some(t) = self.thumbs.get(path) {
            return t.clone();
        }
        let tex = image::open(path).ok().map(|img| {
            let img = img.thumbnail(240, 135).to_rgba8();
            let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            ctx.load_texture(path.display().to_string(), ci, egui::TextureOptions::LINEAR)
        });
        self.thumbs.insert(path.to_path_buf(), tex.clone());
        tex
    }
}


// ---------------- form rows ----------------

/// Two-column form bound to the document. Each row is: label | control | reset (↺) when
/// the value is set in the file (reset removes it, so the default/preset applies).
struct Form<'a> {
    doc: &'a mut DocumentMut,
    changed: bool,
}

impl Form<'_> {
    fn reset(&mut self, ui: &mut egui::Ui, path: &[&str]) {
        if get(self.doc, path).is_some() {
            if ui.small_button("\u{21BA}").on_hover_text("Back to the default").clicked() {
                unset(self.doc, path);
                self.changed = true;
            }
        } else {
            ui.label("");
        }
    }

    fn float(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], range: std::ops::RangeInclusive<f64>, default: f64, hint: &str) {
        ui.label(label).on_hover_text(hint);
        let mut v = get_f(self.doc, path).unwrap_or(default);
        if ui.add(egui::Slider::new(&mut v, range).clamping(egui::SliderClamping::Never)).on_hover_text(hint).changed() {
            set(self.doc, path, round3(v));
            self.changed = true;
        }
        self.reset(ui, path);
        ui.end_row();
    }

    fn int(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], range: std::ops::RangeInclusive<i64>, default: i64, hint: &str) {
        ui.label(label).on_hover_text(hint);
        let mut v = get_f(self.doc, path).map_or(default, |f| f.round() as i64);
        if ui.add(egui::Slider::new(&mut v, range)).on_hover_text(hint).changed() {
            set(self.doc, path, v);
            self.changed = true;
        }
        self.reset(ui, path);
        ui.end_row();
    }

    fn check(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], default: bool, hint: &str) {
        ui.label(label).on_hover_text(hint);
        let mut v = get_b(self.doc, path).unwrap_or(default);
        if ui.checkbox(&mut v, "").on_hover_text(hint).changed() {
            set(self.doc, path, v);
            self.changed = true;
        }
        self.reset(ui, path);
        ui.end_row();
    }

    fn text(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], default: &str, hint: &str) {
        ui.label(label).on_hover_text(hint);
        let mut v = get_s(self.doc, path).unwrap_or_else(|| default.to_string());
        if ui.add(egui::TextEdit::singleline(&mut v).desired_width(260.0)).on_hover_text(hint).changed() {
            set(self.doc, path, v);
            self.changed = true;
        }
        self.reset(ui, path);
        ui.end_row();
    }

    fn choice(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], options: &[String], default: &str, hint: &str) {
        ui.label(label).on_hover_text(hint);
        let cur = get_s(self.doc, path).unwrap_or_else(|| default.to_string());
        let mut pick = cur.clone();
        egui::ComboBox::from_id_salt(path.join(".")).selected_text(&cur).width(200.0).show_ui(ui, |ui| {
            for o in options {
                ui.selectable_value(&mut pick, o.clone(), o);
            }
        });
        if pick != cur {
            set(self.doc, path, pick);
            self.changed = true;
        }
        self.reset(ui, path);
        ui.end_row();
    }

    fn color(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], default: &str, hint: &str) {
        ui.label(label).on_hover_text(hint);
        let hex = get_s(self.doc, path).unwrap_or_else(|| default.to_string());
        let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xffffff);
        let mut rgb = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
        if ui.color_edit_button_srgb(&mut rgb).on_hover_text(hint).changed() {
            set(self.doc, path, format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]));
            self.changed = true;
        }
        self.reset(ui, path);
        ui.end_row();
    }

    /// File (or folder) path with a Browse… button; returns the current path.
    fn file(&mut self, ui: &mut egui::Ui, label: &str, path: &[&str], filter: Option<(&str, &[&str])>, hint: &str) -> Option<PathBuf> {
        ui.label(label).on_hover_text(hint);
        let mut v = get_s(self.doc, path).unwrap_or_default();
        ui.horizontal(|ui| {
            if ui.add(egui::TextEdit::singleline(&mut v).desired_width(220.0).hint_text("(none)")).on_hover_text(hint).changed() {
                if v.trim().is_empty() {
                    unset(self.doc, path);
                } else {
                    set(self.doc, path, v.clone());
                }
                self.changed = true;
            }
            if ui.button("Browse\u{2026}").clicked() {
                let start = Path::new(&v).parent().filter(|p| p.is_dir()).map(Path::to_path_buf);
                let mut dlg = rfd::FileDialog::new();
                if let Some(d) = start {
                    dlg = dlg.set_directory(d);
                }
                let picked = match filter {
                    Some((name, exts)) => dlg.add_filter(name, exts).pick_file(),
                    None => dlg.pick_folder(),
                };
                if let Some(p) = picked {
                    v = p.display().to_string();
                    set(self.doc, path, v.clone());
                    self.changed = true;
                }
            }
        });
        self.reset(ui, path);
        ui.end_row();
        Some(PathBuf::from(&v)).filter(|_| !v.trim().is_empty())
    }
}

fn grid(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(3).spacing([14.0, 8.0]).striped(true).min_col_width(150.0).show(ui, add);
}

fn heading(ui: &mut egui::Ui, text: &str, sub: &str) {
    ui.add_space(4.0);
    ui.heading(text);
    if !sub.is_empty() {
        ui.label(egui::RichText::new(sub).weak());
    }
    ui.add_space(6.0);
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.checked.elapsed() > Duration::from_secs(1) {
            self.checked = Instant::now();
            self.running = desktop::is_running();
            self.reload_if_edited();
        }
        ctx.request_repaint_after(Duration::from_millis(500));

        egui::SidePanel::left("pages").resizable(false).exact_width(170.0).show(ctx, |ui| {
            ui.add_space(10.0);
            ui.heading("rwall");
            ui.add_space(8.0);
            for (p, name) in PAGES {
                ui.selectable_value(&mut self.page, p, name);
            }
            ui.add_space(24.0);
            ui.separator();
            let (txt, col) = if self.running {
                ("Wallpaper running", egui::Color32::from_rgb(110, 200, 120))
            } else {
                ("Wallpaper stopped", ui.visuals().weak_text_color())
            };
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, col);
                ui.label(egui::RichText::new(txt).color(col));
            });
            ui.add(egui::Label::new(egui::RichText::new(&self.status).small().weak()).wrap());
        });

        let mut form_changed = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            // the window's real width: without this, one long unbreakable line (a file path)
            // widens the page for good and everything else runs off the right edge
            let width = ui.available_width();
            egui::ScrollArea::vertical().id_salt(self.page as u8).auto_shrink(false).show(ui, |ui| {
                ui.set_max_width(width - 16.0);
                let page = self.page;
                match page {
                    Page::Wallpaper => self.page_wallpaper(ui, &mut form_changed),
                    Page::Pictures => self.page_pictures(ui, ctx, &mut form_changed),
                    Page::Looks => self.page_looks(ui, &mut form_changed),
                    _ => {
                        let base_fx = self.base_fx.clone();
                        let mut f = Form { doc: &mut self.doc, changed: false };
                        match page {
                            Page::Effects => page_effects(ui, &mut f, &base_fx),
                            Page::Weather => page_weather(ui, &mut f),
                            Page::Light => page_light(ui, &mut f),
                            Page::BadWeather => page_bad_weather(ui, &mut f),
                            Page::Widget => page_widget(ui, &mut f),
                            Page::Notes => page_notes(ui, &mut f, &self.path),
                            Page::Piano => page_piano(ui, &mut f),
                            Page::Sound => page_sound(ui, &mut f),
                            Page::Performance => page_performance(ui, &mut f),
                            _ => {}
                        }
                        form_changed |= f.changed;
                    }
                }
            });
        });

        if form_changed {
            self.changed_at = Some(Instant::now());
            self.refresh_base();
        }
        // save shortly after the last change, so a slider drag isn't hundreds of writes
        if self.changed_at.is_some_and(|t| t.elapsed() > Duration::from_millis(400)) {
            self.changed_at = None;
            self.save();
        }
        if self.changed_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn on_exit(&mut self) {
        if self.changed_at.take().is_some() {
            self.save();
        }
    }
}

impl App {
    fn page_wallpaper(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        heading(ui, "Wallpaper", "Start, stop, and how hard it works. Hover any setting for help.");
        ui.horizontal(|ui| {
            let exe = std::env::current_exe().ok();
            if self.running {
                if ui.button("\u{27F3} Restart").clicked() {
                    if let Some(e) = &exe {
                        let _ = std::process::Command::new(e).spawn(); // a new instance replaces the old one
                    }
                }
                if ui.button("\u{25A0} Stop").clicked() {
                    desktop::quit_running();
                }
            } else if ui.button("\u{25B6} Start wallpaper").clicked() {
                if let Some(e) = &exe {
                    match std::process::Command::new(e).spawn() {
                        Ok(_) => self.status = "Starting\u{2026}".into(),
                        Err(err) => self.status = format!("Could not start: {err}"),
                    }
                }
            }
        });
        ui.add_space(6.0);
        if ui.checkbox(&mut self.startup, "Start with Windows").changed() {
            if let Err(e) = desktop::set_startup(self.startup) {
                self.status = format!("Start with Windows: {e}");
                self.startup = desktop::startup_enabled();
            }
        }
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Frame rate and the other GPU savings are on the Performance page.").weak());
        let _ = &changed;
        ui.add_space(12.0);
        ui.add(egui::Label::new(egui::RichText::new(format!("Settings file: {}", self.path.display())).small().weak()).truncate())
            .on_hover_text(self.path.display().to_string());

        ui.add_space(20.0);
        ui.separator();
        ui.strong("Reset");
        ui.label(egui::RichText::new("Put every setting back to how it was on a fresh install: pictures, effects, weather, widget and piano. Start with Windows isn't changed.").weak());
        ui.add_space(4.0);
        if self.confirm_reset {
            ui.colored_label(ui.visuals().warn_fg_color, "Reset everything? Your current settings are kept as a backup, and you can undo it while this window is open.");
            ui.horizontal(|ui| {
                if ui.button("Yes, reset everything").clicked() {
                    self.confirm_reset = false;
                    self.reset_all();
                }
                if ui.button("Cancel").clicked() {
                    self.confirm_reset = false;
                }
            });
        } else {
            ui.horizontal(|ui| {
                if ui.button("Reset all settings\u{2026}").clicked() {
                    self.confirm_reset = true;
                }
                if self.can_undo_reset && ui.button("Undo reset").on_hover_text("Bring back the settings from before the reset").clicked() {
                    self.undo_reset();
                }
            });
        }
    }

    fn backup_path(&self) -> PathBuf {
        self.path.with_extension("toml.bak")
    }

    /// Replace the settings with the fresh-install template, keeping a backup.
    fn reset_all(&mut self) {
        if self.changed_at.take().is_some() {
            self.save();
        }
        if let Err(e) = std::fs::copy(&self.path, self.backup_path()) {
            self.status = format!("Not reset: couldn't make a backup ({e})");
            return;
        }
        self.replace_with(config::TEMPLATE.to_string());
        self.can_undo_reset = true;
        self.status = format!("All settings reset. The old ones are in {}", self.backup_path().display());
    }

    fn undo_reset(&mut self) {
        match std::fs::read_to_string(self.backup_path()) {
            Ok(old) => {
                self.replace_with(old);
                self.can_undo_reset = false;
                self.status = "Your settings are back".into();
            }
            Err(e) => self.status = format!("Couldn't read the backup: {e}"),
        }
    }

    /// Write `text` as the settings file and show it.
    fn replace_with(&mut self, text: String) {
        match text.parse::<DocumentMut>() {
            Ok(doc) => {
                self.doc = doc;
                self.thumbs.clear();
                self.refresh_base();
                self.save();
            }
            Err(e) => self.status = format!("Settings not changed: {e}"),
        }
    }

    fn page_pictures(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, changed: &mut bool) {
        heading(ui, "Pictures", "One picture per part of the day \u{2014} the same scene with the same framing. They blend along the real sun.");
        ui.label(
            "Make your own with any AI image generator (ChatGPT, Gemini, Copilot, Midjourney\u{2026}): copy the Day prompt, \
             generate and save the picture. Then for Dawn, Dusk and Night, upload that Day picture as the reference image and \
             paste their prompt, so all four show the same scene. Pick each file with Choose picture.",
        );
        ui.add_space(4.0);
        *changed |= self.scene_gallery(ui, ctx);
        // the cards below edit the chosen scene, or [images] while there are no scenes yet
        let base: Vec<String> = match active_scene(&self.doc) {
            Some(n) => vec!["scenes".into(), n],
            None => vec!["images".into()],
        };
        let at = |key: &str| -> Vec<String> { base.iter().cloned().chain([key.to_string()]).collect() };
        let idea_path = at("idea");
        let idea_path = keys(&idea_path);
        let mut idea = get_s(&self.doc, &idea_path).unwrap_or_default();
        egui::CollapsingHeader::new("Change the scene in the prompts (optional)").show(ui, |ui| {
            ui.label(egui::RichText::new("Describe your own scene, or leave it empty to use the example.").weak());
            let edit = egui::TextEdit::multiline(&mut idea).desired_rows(2).desired_width(f32::INFINITY).hint_text(DEFAULT_IDEA);
            if ui.add(edit).changed() {
                if idea.trim().is_empty() {
                    unset(&mut self.doc, &idea_path);
                } else {
                    set(&mut self.doc, &idea_path, idea.clone());
                }
                *changed = true;
            }
        });
        let idea = if idea.trim().is_empty() { DEFAULT_IDEA.to_string() } else { idea.trim().to_string() };
        ui.add_space(6.0);
        // where the sky ends: the water's perspective starts there
        let hz_path = at("horizon");
        let hz_path = keys(&hz_path);
        let day = get_s(&self.doc, &keys(&at("day"))).filter(|s| !s.trim().is_empty()).map(PathBuf::from);
        let auto = day.map(|p| self.auto_horizon(&p)).unwrap_or(0.0);
        let mut f = Form { doc: &mut self.doc, changed: false };
        grid(ui, "horizon", |ui| {
            let found = if auto > 0.0 { format!("found {:.0} % in the day picture", auto * 100.0) } else { "no sky found (a view from above)".into() };
            f.int(ui, "Sky ends at (% from top)", &hz_path, 0..=90, (auto * 100.0).round() as i64,
                &format!("Ripples on the water are smaller near this line and bigger up close. 0 = no sky (a view from above). \
                          Without a value it's found in each picture ({found}); \u{21BA} goes back to that."));
        });
        *changed |= f.changed;
        ui.add_space(8.0);

        // water / trees mask, painted by hand or by an AI (no mask = nothing moves)
        let mask_path = at("mask");
        let mask_path = keys(&mask_path);
        let mask = get_s(&self.doc, &mask_path).filter(|s| !s.trim().is_empty()).map(PathBuf::from);
        let day = get_s(&self.doc, &keys(&at("day"))).filter(|s| !s.trim().is_empty()).map(PathBuf::from);
        egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.strong("Pond water & trees in the wind");
                ui.label(egui::RichText::new("Where the water ripples and the trees sway.").weak());
            });
            ui.add_space(4.0);
            match &mask {
                Some(p) => {
                    ui.label(format!("Mask: {}", p.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned())))
                        .on_hover_text(p.display().to_string());
                }
                None => {
                    ui.label("No mask yet: water and trees stay still. Make one with the prompt below.");
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Choose mask\u{2026}").on_hover_text("A picture the same shape as your scene: red = water, cyan = waterfalls, green = trees, blue = bushes, black = still").clicked() {
                    let mut dlg = rfd::FileDialog::new().add_filter("Pictures", &["png", "jpg", "jpeg", "webp", "bmp"]);
                    if let Some(d) = mask.as_ref().or(day.as_ref()).and_then(|p| p.parent()).filter(|d| d.is_dir()) {
                        dlg = dlg.set_directory(d);
                    }
                    if let Some(p) = dlg.pick_file() {
                        set(&mut self.doc, &mask_path, p.display().to_string());
                        *changed = true;
                    }
                }
                if mask.is_some() && ui.button("Remove").clicked() {
                    unset(&mut self.doc, &mask_path);
                    *changed = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Prompt for AI (give it the Day picture)").small().strong());
                if ui.small_button("Copy").on_hover_text("Copy, then paste it into your AI image generator with the Day picture attached").clicked() {
                    ctx.copy_text(crate::motion::AI_PROMPT.to_string());
                    self.status = "Mask prompt copied \u{2014} paste it into your AI image generator with the Day picture".into();
                }
            });
            egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).corner_radius(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(egui::RichText::new(crate::motion::AI_PROMPT).small()).wrap().selectable(true));
            });
        });
        ui.add_space(8.0);

        // in the order to make them: day first, the others from it
        let slots = [
            (0, "Day", "day", "Daytime. Make this one first."),
            (1, "Dawn", "dawn", "Around sunrise."),
            (2, "Dusk", "dusk", "Around sunset."),
            (3, "Night", "night", "At night. Also used whenever another picture is missing."),
        ];
        for (n, (time, name, key, about)) in slots.into_iter().enumerate() {
            let pic_path = at(key);
            let pic_path = keys(&pic_path);
            egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{}. {name}", n + 1));
                    ui.label(egui::RichText::new(about).weak());
                });
                ui.add_space(4.0);
                let path = get_s(&self.doc, &pic_path).filter(|s| !s.trim().is_empty()).map(PathBuf::from);
                ui.horizontal(|ui| {
                    let (w, h) = (192.0, 108.0);
                    match path.as_ref().and_then(|p| self.thumb(ctx, p)) {
                        Some(t) => {
                            let s = t.size_vec2();
                            let k = (w / s.x).min(h / s.y);
                            ui.add(egui::Image::new(egui::load::SizedTexture::new(t.id(), s * k)));
                        }
                        None => {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
                            ui.painter().rect_filled(r, 6.0, ui.visuals().faint_bg_color);
                            let msg = if path.is_some() { "Can't open this file" } else { "No picture yet" };
                            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, msg, egui::FontId::proportional(13.0), ui.visuals().weak_text_color());
                        }
                    }
                    ui.vertical(|ui| {
                        if let Some(p) = &path {
                            let file = p.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
                            ui.add(egui::Label::new(egui::RichText::new(file).strong()).truncate()).on_hover_text(p.display().to_string());
                            let dir = p.parent().map_or(String::new(), |d| d.display().to_string());
                            ui.add(egui::Label::new(egui::RichText::new(dir).small().weak()).truncate());
                            ui.add_space(4.0);
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Choose picture\u{2026}").clicked() {
                                let mut dlg = rfd::FileDialog::new().add_filter("Pictures and videos", &["png", "jpg", "jpeg", "webp", "bmp", "mp4", "m4v", "mov", "wmv", "avi", "mkv", "webm"]);
                                if let Some(d) = path.as_ref().and_then(|p| p.parent()).filter(|d| d.is_dir()) {
                                    dlg = dlg.set_directory(d);
                                }
                                if let Some(p) = dlg.pick_file() {
                                    set(&mut self.doc, &pic_path, p.display().to_string());
                                    *changed = true;
                                }
                            }
                            if path.is_some() && ui.button("Remove").clicked() {
                                unset(&mut self.doc, &pic_path);
                                *changed = true;
                            }
                        });
                    });
                });
                ui.add_space(6.0);
                let prompt = prompt_for(&idea, time);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Prompt for AI").small().strong());
                    if ui.small_button("Copy").on_hover_text("Copy, then paste it into your AI image generator").clicked() {
                        ctx.copy_text(prompt.clone());
                        self.status = format!("{name} prompt copied \u{2014} paste it into your AI image generator");
                    }
                });
                egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).corner_radius(4.0).inner_margin(8.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(egui::RichText::new(&prompt).small()).wrap().selectable(true));
                });
            });
            ui.add_space(8.0);
        }

        let mut f = Form { doc: &mut self.doc, changed: false };
        grid(ui, "timeline", |ui| {
            f.choice(ui, "Time shown", &["images", "mode"], &strings(&["auto", "dawn", "day", "dusk", "night"]), "auto",
                "auto = the real time. Or hold one part of the day (you can also type \"17:30\" in the file).");
            f.int(ui, "Dawn hold (min)", &["images", "dawn_minutes"], 0..=240, 60, "How long the dawn picture stays fully visible, centred on sunrise.");
            f.int(ui, "Dusk hold (min)", &["images", "dusk_minutes"], 0..=240, 60, "How long the dusk picture stays fully visible, centred on sunset.");
            f.choice(ui, "Fast-forward", &["images", "timelapse"], &strings(&["0", "360", "1440"]), "0",
                "Demo: 360 = a day in 4 minutes, 1440 = a day in 1 minute, 0 = off.");
        });
        // timelapse must be a number in the file
        if let Some(s) = get_s(f.doc, &["images", "timelapse"]) {
            set(f.doc, &["images", "timelapse"], s.parse::<i64>().unwrap_or(0));
        }
        *changed |= f.changed;
    }
}


impl App {
    /// Scene cards (click one to show it) and New / Rename / Duplicate / Delete.
    fn scene_gallery(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) -> bool {
        let mut changed = false;
        let names = scene_names(&self.doc);
        let active = active_scene(&self.doc);
        ui.add_space(6.0);
        ui.strong("Scenes");
        ui.label(egui::RichText::new("Each scene has its own day, dawn, dusk and night pictures. Click one to show it on the desktop.").weak());
        ui.add_space(4.0);
        let (cw, ch) = (160.0, 90.0);
        let accent = egui::Color32::from_rgb(255, 205, 110);
        let mut pick: Option<String> = None;
        let mut make = false;
        ui.horizontal_wrapped(|ui| {
            for name in &names {
                let first = ["day", "dawn", "dusk", "night"].iter()
                    .find_map(|k| get_s(&self.doc, &["scenes", name, k]).filter(|s| !s.trim().is_empty()))
                    .map(PathBuf::from);
                let tex = first.and_then(|p| self.thumb(ctx, &p));
                let selected = active.as_deref() == Some(name.as_str());
                ui.vertical(|ui| {
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(cw, ch), egui::Sense::click());
                    let paint = ui.painter();
                    match &tex {
                        Some(t) => {
                            paint.image(t.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => {
                            paint.rect_filled(r, 6.0, ui.visuals().faint_bg_color);
                            paint.text(r.center(), egui::Align2::CENTER_CENTER, "No pictures yet", egui::FontId::proportional(12.0), ui.visuals().weak_text_color());
                        }
                    }
                    let stroke = if selected {
                        egui::Stroke::new(3.0_f32, accent)
                    } else if resp.hovered() {
                        egui::Stroke::new(1.5_f32, ui.visuals().text_color())
                    } else {
                        egui::Stroke::new(1.0_f32, ui.visuals().weak_text_color())
                    };
                    paint.rect_stroke(r, 6.0, stroke, egui::StrokeKind::Outside);
                    if resp.on_hover_text(if selected { "Showing on the desktop" } else { "Show this scene" }).clicked() && !selected {
                        pick = Some(name.clone());
                    }
                    let text = egui::RichText::new(name);
                    ui.add_sized([cw, 18.0], egui::Label::new(if selected { text.strong().color(accent) } else { text }).truncate());
                });
            }
            ui.vertical(|ui| {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(cw, ch), egui::Sense::click());
                let hover = resp.hovered();
                ui.painter().rect_filled(r, 6.0, if hover { ui.visuals().widgets.hovered.bg_fill } else { ui.visuals().faint_bg_color });
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "+ New scene", egui::FontId::proportional(14.0), ui.visuals().text_color());
                if resp.on_hover_text("Add a scene with its own 4 pictures").clicked() {
                    make = true;
                }
                ui.add_sized([cw, 18.0], egui::Label::new(""));
            });
        });
        if let Some(name) = pick {
            set(&mut self.doc, &["images", "scene"], name.clone());
            self.rename = None;
            self.confirm_delete = false;
            self.status = format!("Showing \u{201C}{name}\u{201D}");
            changed = true;
        }
        if make {
            let had = !names.is_empty();
            let name = new_scene(&mut self.doc);
            self.rename = Some(name.clone()); // ready to type a name
            self.confirm_delete = false;
            self.status = if had || active_scene(&self.doc).is_none() {
                format!("New scene \u{201C}{name}\u{201D}: pick its pictures below")
            } else {
                format!("New scene \u{201C}{name}\u{201D}. Your earlier pictures are in \u{201C}My pictures\u{201D}")
            };
            changed = true;
        }

        // actions on the scene being shown
        if let Some(name) = active_scene(&self.doc) {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(mut buf) = self.rename.take() {
                    ui.label("Name:");
                    let edit = ui.add(egui::TextEdit::singleline(&mut buf).desired_width(220.0));
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Save name").clicked() || enter {
                        match rename_scene(&mut self.doc, &name, &buf) {
                            Ok(()) => changed = true,
                            Err(e) => {
                                self.status = e;
                                self.rename = Some(buf);
                            }
                        }
                    } else if !ui.button("Cancel").clicked() {
                        self.rename = Some(buf); // still typing
                    }
                } else if self.confirm_delete {
                    ui.colored_label(ui.visuals().warn_fg_color, format!("Delete \u{201C}{name}\u{201D}? The picture files stay on your disk."));
                    if ui.button("Yes, delete").clicked() {
                        delete_scene(&mut self.doc, &name);
                        self.confirm_delete = false;
                        self.status = format!("Deleted \u{201C}{name}\u{201D}");
                        changed = true;
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm_delete = false;
                    }
                } else {
                    ui.label(egui::RichText::new(format!("\u{201C}{name}\u{201D}")).strong());
                    if ui.button("Rename").clicked() {
                        self.rename = Some(name.clone());
                    }
                    if ui.button("Duplicate").on_hover_text("A copy with the same pictures, to make a variation").clicked() {
                        if let Some(copy) = duplicate_scene(&mut self.doc, &name) {
                            self.status = format!("Made \u{201C}{copy}\u{201D}");
                            changed = true;
                        }
                    }
                    if ui.button("Delete\u{2026}").clicked() {
                        self.confirm_delete = true;
                    }
                }
            });
        }
        ui.add_space(10.0);
        changed
    }
}


/// The weathers that have their own look: config key, label, built-in preset, weather::SIMS index.
const LOOKS: [(&str, &str, &str, usize); 5] = [
    ("clear_day", "Clear day", "sunny", 1),
    ("clear_night", "Clear night", "night", 1),
    ("rain", "Rain", "rain", 2),
    ("storm", "Storm", "storm", 3),
    ("snow", "Snow", "snowfall", 4),
];

impl App {
    fn page_looks(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        heading(ui, "Weather looks", "Each weather has its own look \u{2014} particles and effects \u{2014} used while live weather is on. It goes on top of the Effects page.");
        ui.horizontal_wrapped(|ui| {
            for (i, look) in LOOKS.iter().enumerate() {
                ui.selectable_value(&mut self.looks_sel, i, look.1);
            }
        });
        ui.add_space(6.0);
        let (cond, label, builtin, sim) = LOOKS[self.looks_sel];

        // preview on the desktop: force this weather look, or go back to the real weather
        let shown = get_s(&self.doc, &["weather", "simulate"]).unwrap_or_else(|| "live".into());
        let sim_name = crate::weather::SIMS[sim];
        ui.horizontal_wrapped(|ui| {
            if shown == sim_name {
                ui.label(egui::RichText::new(format!("Showing {label} on the desktop")).color(egui::Color32::from_rgb(110, 200, 120)));
            } else if ui.button(format!("Preview {label} on the desktop")).clicked() {
                set(&mut self.doc, &["weather", "simulate"], sim_name);
                *changed = true;
            }
            if shown != "live" && ui.button("Back to live weather").clicked() {
                set(&mut self.doc, &["weather", "simulate"], "live");
                *changed = true;
            }
        });
        if sim == 1 {
            ui.label(egui::RichText::new("Clear shows the day or the night look depending on the time shown.").small().weak());
        }
        ui.add_space(8.0);

        let root: toml::Table = self.doc.to_string().parse().unwrap_or_default();
        let mut presets = config::builtin_preset_names();
        if let Some(t) = root.get("presets").and_then(|v| v.as_table()) {
            presets.extend(t.keys().filter(|k| !presets.contains(k)).cloned().collect::<Vec<_>>());
        }
        let name = root.get("weather").and_then(|w| w.get(cond)).and_then(|v| v.as_str()).unwrap_or(builtin).to_string();
        // what you see now: Effects defaults <- base preset <- [effects] <- this weather's look
        let mut eff = self.base_fx.clone();
        if let Some(t) = root.get("effects").and_then(|v| v.as_table()) {
            for (k, v) in t {
                eff.insert(k.clone(), v.clone());
            }
        }
        if let Some(t) = config::find_preset(&root, &name) {
            for (k, v) in t {
                eff.insert(k, v);
            }
        }

        let mut f = Form { doc: &mut self.doc, changed: false };
        grid(ui, "look_preset", |ui| {
            f.choice(ui, "Look", &["weather", cond], &presets, builtin,
                "Which preset this weather uses. Changes below are saved into that preset, so every weather using it changes too.");
        });
        ui.add_space(8.0);
        let path = |key: &'static str| ["presets", name.as_str(), key];
        let num = |key: &str, d: f64| fx_f(&eff, key, d);
        ui.strong("Particles");
        grid(ui, "look_particles", |ui| {
            let kind = eff.get("particles").and_then(|v| v.as_str()).unwrap_or("none").to_string();
            f.choice(ui, "Kind", &path("particles"), &strings(&["none", "snow", "rain", "fireflies", "bokeh", "dust", "stars", "petals"]), &kind, "");
            f.int(ui, "Amount", &path("amount"), 0..=3000, num("amount", 120.0) as i64, "How many. Rain gets fewer or more with how hard it really rains.");
            f.float(ui, "Size", &path("size"), 0.2..=5.0, num("size", 1.0), "");
            f.float(ui, "Fall speed", &path("fall_speed"), -2.0..=4.0, num("fall_speed", 1.0), "Negative = they rise. (Sideways drift follows the real wind.)");
            let col = eff.get("color").and_then(|v| v.as_str()).unwrap_or("#ffffff").to_string();
            f.color(ui, "Colour", &path("color"), &col, "");
        });
        ui.add_space(8.0);
        ui.strong("Picture");
        grid(ui, "look_picture", |ui| {
            f.float(ui, "Saturation", &path("saturation"), 0.0..=2.0, num("saturation", 1.0), "1 = as painted.");
            f.float(ui, "Brightness", &path("brightness"), 0.3..=1.7, num("brightness", 1.0), "1 = as painted. For a darker sky without losing colour, use Bad weather (Shadows / Highlights) instead.");
            f.float(ui, "Glow (bloom)", &path("glow"), 0.0..=1.0, num("glow", 0.2), "");
            f.float(ui, "Light sweep", &path("sweep"), 0.0..=1.0, num("sweep", 0.15), "");
            f.float(ui, "Vignette", &path("vignette"), 0.0..=1.0, num("vignette", 0.35), "Darker edges.");
            f.float(ui, "Lightning", &path("lightning"), 0.0..=1.0, num("lightning", 0.0), "Storm flashes.");
        });
        *changed |= f.changed;
        ui.add_space(8.0);
        ui.label(egui::RichText::new(format!("Saved as [presets.{name}] in the settings file. \u{21BA} puts a value back to the built-in look.")).small().weak());
    }
}

fn fx_f(base: &toml::Table, key: &str, d: f64) -> f64 {
    base.get(key).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).unwrap_or(d)
}

fn page_effects(ui: &mut egui::Ui, f: &mut Form, base: &toml::Table) {
    heading(ui, "Effects", "Start from a preset, then adjust. A \u{21BA} means you changed it; click it to go back to the preset. \
        With live weather on, each weather's own look (see Weather looks) goes on top of these.");
    let mut presets = config::builtin_preset_names();
    if let Some(t) = get(f.doc, &["presets"]).and_then(|i| i.as_table_like()) {
        presets.extend(t.iter().map(|(k, _)| k.to_string()));
    }
    presets.insert(0, String::new());
    grid(ui, "preset", |ui| {
        f.choice(ui, "Preset", &["preset"], &presets, "", "The base look. The weather can swap it (see Weather).");
    });
    let groups: [(&str, &[(&str, &str, f64, f64, &str)]); 4] = [
        ("Motion", &[
            ("speed", "Speed", 0.0, 3.0, "Speed of every animation."),
            ("zoom", "Zoom pulse", 0.0, 1.0, "Slow breathing zoom."),
            ("pan", "Pan drift", 0.0, 1.0, "Slow drift around the picture."),
        ]),
        ("Distortion", &[
            ("heat", "Heat haze", 0.0, 1.0, "Shimmer near the bottom; fades in strong wind."),
            ("water", "Pond water", 0.0, 1.0, "Ripples and sparkles on the ponds and lakes in the picture."),
            ("trees", "Trees in the wind", 0.0, 1.0, "Leaves sway, harder when the real wind blows."),
            ("pixel_rows", "Art pixel rows", 90.0, 1080.0, "How many art pixels tall the picture is. Trees and water move by whole art pixels, like hand-made pixel art. Count the blocks in your picture: smaller number = bigger pixels."),
        ]),
        ("Colour", &[
            ("hue", "Hue cycling", 0.0, 1.0, "Slowly cycles all colours."),
            ("saturation", "Saturation", 0.0, 2.0, "0 = black and white, 1 = as painted."),
            ("brightness", "Brightness", 0.3, 1.7, "1 = as painted."),
        ]),
        ("Light", &[
            ("glow", "Glow (bloom)", 0.0, 1.0, "Soft glow around bright areas."),
            ("sweep", "Light sweep", 0.0, 1.0, "A slow band of light across the picture."),
            ("vignette", "Vignette", 0.0, 1.0, "Darker edges."),
            ("chroma", "Colour fringe", 0.0, 1.0, "Chromatic aberration."),
            ("grain", "Film grain", 0.0, 1.0, ""),
            ("lightning", "Lightning", 0.0, 1.0, "Storm flashes."),
        ]),
    ];
    for (title, items) in groups {
        ui.add_space(8.0);
        ui.strong(title);
        grid(ui, title, |ui| {
            for &(key, label, lo, hi, hint) in items {
                f.float(ui, label, &["effects", key], lo..=hi, fx_f(base, key, 0.0), hint);
            }
        });
    }
    ui.add_space(8.0);
    ui.strong("Particles");
    grid(ui, "particles", |ui| {
        let kind = base.get("particles").and_then(|v| v.as_str()).unwrap_or("none").to_string();
        f.choice(ui, "Kind", &["effects", "particles"], &strings(&["none", "snow", "rain", "fireflies", "bokeh", "dust", "stars", "petals"]), &kind, "");
        f.int(ui, "Amount", &["effects", "amount"], 0..=3000, fx_f(base, "amount", 120.0) as i64, "How many. The GPU handles thousands.");
        f.float(ui, "Size", &["effects", "size"], 0.2..=5.0, fx_f(base, "size", 1.0), "");
        f.float(ui, "Fall speed", &["effects", "fall_speed"], -2.0..=4.0, fx_f(base, "fall_speed", 1.0), "Negative = they rise.");
        f.float(ui, "Wind", &["effects", "wind"], -2.0..=2.0, fx_f(base, "wind", 0.2), "Sideways drift. Live weather sets this from the real wind.");
        let gusts = base.get("wind_gusts").and_then(|v| v.as_bool()).unwrap_or(true);
        f.check(ui, "Wind gusts", &["effects", "wind_gusts"], gusts, "Curling breeze ribbons sweeping across strong wind.");
        let col = base.get("color").and_then(|v| v.as_str()).unwrap_or("#ffffff").to_string();
        f.color(ui, "Colour", &["effects", "color"], &col, "");
    });
}

fn page_weather(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Weather", "Live weather changes the look. The weather now comes from the nearest airport's report; the forecast fills in.");
    grid(ui, "weather", |ui| {
        f.check(ui, "Live weather", &["weather", "enabled"], true, "Follow the real weather (free, no account).");
        f.text(ui, "City", &["weather", "city"], "Phnom Penh", "Your city, looked up once (any city name Open-Meteo knows).");
        f.text(ui, "Airport (ICAO)", &["weather", "station"], "", "Empty = the nearest airport. Or a code like VDTI, or \"off\" for the forecast only.");
        f.int(ui, "Airport within (km)", &["weather", "station_max_km"], 5..=200, 10, "Farther than this: use the forecast.");
        f.int(ui, "Report max age (min)", &["weather", "observation_max_minutes"], 10..=360, 90, "Older airport reports are ignored in favour of the forecast.");
        f.int(ui, "Check every (min)", &["weather", "check_minutes"], 5..=180, 30, "How often to fetch the weather.");
        f.float(ui, "Rain at least (mm/h)", &["weather", "min_rain_mm_per_hour"], 0.0..=5.0, 1.0, "Lighter rain shows as cloudy.");
        f.choice(ui, "Try a look", &["weather", "simulate"], &strings(&crate::weather::SIMS), "live", "Force a weather look to preview it; live = the real weather.");
    });
    ui.add_space(8.0);
    ui.strong("Preset for each weather");
    let root: toml::Table = f.doc.to_string().parse().unwrap_or_default();
    let mut presets = config::builtin_preset_names();
    if let Some(t) = root.get("presets").and_then(|v| v.as_table()) {
        presets.extend(t.keys().cloned());
    }
    grid(ui, "weather_presets", |ui| {
        for (cond, label, d) in [
            ("clear_day", "Clear day", "sunny"), ("clear_night", "Clear night", "night"),
            ("rain", "Rain", "rain"), ("storm", "Storm", "storm"), ("snow", "Snow", "snowfall"),
        ] {
            f.choice(ui, label, &["weather", cond], &presets, d, "Effects preset used in this weather.");
        }
    });
}

fn page_light(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Light & colour", "A colour grade that follows the time of day: blue hour, sunrise, golden hour, sunset.");
    grid(ui, "light", |ui| {
        f.float(ui, "Time-of-day colour", &["light", "amount"], 0.0..=2.0, 1.0, "0 = off, 1 = default strength.");
        f.float(ui, "Weather on the light", &["light", "weather_amount"], 0.0..=2.0, 1.0, "How much clouds, rain and fog change the light. 0 = off.");
    });
    for (name, tint, strength, exposure, contrast, sat) in grade::moment_defaults() {
        let title = name.replace('_', " ");
        egui::CollapsingHeader::new(title).id_salt(name).show(ui, |ui| {
            grid(ui, name, |ui| {
                f.color(ui, "Tint", &["light", name, "tint"], tint, "Colour of the light at this moment.");
                f.float(ui, "Tint strength", &["light", name, "strength"], 0.0..=1.0, strength as f64, "");
                f.float(ui, "Exposure", &["light", name, "exposure"], 0.3..=1.7, exposure as f64, "");
                f.float(ui, "Contrast", &["light", name, "contrast"], 0.5..=1.5, contrast as f64, "");
                f.float(ui, "Saturation", &["light", name, "saturation"], 0.0..=2.0, sat as f64, "");
            });
        });
    }
}

fn page_bad_weather(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Bad weather", "Shadows / Highlights, like Photoshop: bad weather pulls the sunlit areas down and leaves the shade alone. Preview it with Weather \u{2192} Try a look.");
    for &(cond, sh, hi, tone, local, night) in grade::TONES {
        egui::CollapsingHeader::new(cond).default_open(cond == "storm" || cond == "rain").show(ui, |ui| {
            grid(ui, cond, |ui| {
                f.int(ui, "Shadows", &["tone", cond, "shadows"], -100..=100, sh as i64, "+ lifts the dark areas, \u{2212} deepens them.");
                f.int(ui, "Highlights", &["tone", cond, "highlights"], -100..=100, hi as i64, "\u{2212} pulls the bright areas down (overcast), + boosts them.");
                f.int(ui, "Tonal width", &["tone", cond, "tone"], 0..=100, tone as i64, "How far into the midtones they reach.");
                f.int(ui, "Local", &["tone", cond, "local"], 0..=100, local as i64, "0 = judge each pixel alone, 100 = by its surroundings (keeps lit windows glowing).");
                f.int(ui, "At night (%)", &["tone", cond, "night"], 0..=100, night as i64, "Strength at night \u{2014} the night picture is already dark.");
            });
        });
    }
}

fn page_widget(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Weather widget", "The panel on the desktop with the weather, the day timeline and the weather chips.");
    grid(ui, "widget", |ui| {
        f.check(ui, "Show the widget", &["widget", "enabled"], false, "");
        f.choice(ui, "Corner", &["widget", "corner"], &strings(&config::CORNERS), "top-right", "Which corner of the screen it sits in.");
        f.int(ui, "Margin", &["widget", "margin"], 0..=200, 32, "Distance from the screen edge.");
        f.float(ui, "Size", &["widget", "scale"], 0.5..=3.0, 1.0, "");
        f.int(ui, "Screen", &["widget", "monitor"], 0..=8, 0, "Which monitor (0 = first).");
        f.check(ui, "Start small", &["widget", "collapsed"], false, "Start as the small pill (click it to open).");
    });
}

/// A switch with its explanation always shown underneath (not only on hover).
fn switch(ui: &mut egui::Ui, f: &mut Form, label: &str, path: &[&str], default: bool, what: &str) {
    let mut v = get_b(f.doc, path).unwrap_or(default);
    if ui.checkbox(&mut v, egui::RichText::new(label).strong()).changed() {
        set(f.doc, path, v);
        f.changed = true;
    }
    ui.indent(path.join("."), |ui| {
        ui.label(egui::RichText::new(what).weak());
    });
    ui.add_space(8.0);
}

fn page_performance(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Performance", "How hard the wallpaper works. The frame rate matters most; the switches below save more.");
    grid(ui, "perf", |ui| {
        f.int(ui, "Frame rate (fps)", &["fps"], 5..=60, 30, "The biggest GPU lever: 30 \u{2192} 20 cuts GPU use ~40 %. 15\u{2013}20 is smooth for slow effects.");
        f.float(ui, "Render scale", &["render_scale"], 0.25..=1.0, 1.0, "Below 1 draws fewer pixels and stretches them. Only helps on 4K screens or weak GPUs.");
    });
    ui.add_space(10.0);
    renderer(ui, f);
    ui.add_space(10.0);
    switch(ui, f, "Pause behind fullscreen apps", &["pause_on_fullscreen"], true,
        "Stops drawing while a game or video is fullscreen.");
    switch(ui, f, "Pause when windows cover the desktop", &["performance", "pause_when_covered"], false,
        "Stops drawing a screen while a maximized window (browser, editor\u{2026}) hides its whole desktop. \
         GPU use drops to 0 % there; it starts again the moment the desktop shows.");
    switch(ui, f, "Smart frame rate", &["performance", "smart_fps"], false,
        "Slow looks (fireflies, dust, drifting) run at 20 fps, which looks the same; falling rain, snow and \
         lightning keep your full frame rate. Saves about a third of the GPU work at 30 fps.");
    switch(ui, f, "Fast picture sampling", &["performance", "fast_sampling"], false,
        "Reads the picture once per pixel instead of three times when Colour fringe is off (Effects). \
         Looks exactly the same, and saves about 6 % of the GPU work.");
}

/// `renderer`: the graphics chip, or Windows' software renderer on the processor.
fn renderer(ui: &mut egui::Ui, f: &mut Form) {
    let cur = get_s(f.doc, &["renderer"]).unwrap_or_else(|| "gpu".into());
    let mut pick = if cur.trim().eq_ignore_ascii_case("cpu") { "cpu" } else { "gpu" };
    ui.label(egui::RichText::new("Draw with").strong());
    ui.horizontal(|ui| {
        ui.radio_value(&mut pick, "gpu", "Graphics chip");
        ui.radio_value(&mut pick, "cpu", "Processor");
    });
    if pick != cur {
        set(f.doc, &["renderer"], pick.to_string());
        f.changed = true;
    }
    ui.indent("renderer", |ui| {
        ui.label(egui::RichText::new(
            "Use the processor when the graphics chip is weak, its driver is broken, or the wallpaper \
             stays black. It costs more of the processor, so the scene is drawn at half size and at most 10 fps; a lower Render scale lightens it further. RWall restarts \
             to switch, and falls back to the processor by itself if the graphics chip won't start.").weak());
    });
    if pick == "cpu" {
        grid(ui, "perf-cpu", |ui| {
            f.int(ui, "Frame rate on the processor", &["cpu_fps"], 5..=30, 10, "While drawing on the processor, the frame rate stays at or below this, and the scene is drawn at half size. 10 keeps it light.");
        });
    }
    ui.add_space(8.0);
}

fn page_sound(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Sound", "Rain, wind, thunder after each lightning flash, birds by day, crickets and owls at night.");
    grid(ui, "sound", |ui| {
        f.check(ui, "Play sounds", &["sound", "enabled"], false, "Off until you switch it on.");
        f.float(ui, "Volume", &["sound", "volume"], 0.0..=1.0, 0.5, "All the sounds together.");
        f.check(ui, "Quiet during fullscreen", &["sound", "mute_fullscreen"], true, "No sound while a game or video is fullscreen.");
        f.float(ui, "Rain", &["sound", "rain"], 0.0..=1.0, 1.0, "");
        f.float(ui, "Thunder", &["sound", "thunder"], 0.0..=1.0, 1.0, "Rolls a moment after each lightning flash.");
        f.float(ui, "Birds", &["sound", "birds"], 0.0..=1.0, 1.0, "A chorus at sunrise, a few songs by day.");
        f.float(ui, "Night", &["sound", "night"], 0.0..=1.0, 1.0, "Crickets, and a gecko or an owl now and then.");
        f.float(ui, "Wind", &["sound", "wind"], 0.0..=1.0, 1.0, "Follows the real wind.");
    });
}

fn page_notes(ui: &mut egui::Ui, f: &mut Form, cfg_path: &Path) {
    heading(ui, "Notes", "Movable, resizable sticky notes with text and todo lists (Ctrl+Alt+N creates a new note).");
    grid(ui, "notes", |ui| {
        f.check(ui, "Show notes on desktop", &["notes", "enabled"], false, "Drag a note's title bar to move it and its bottom-right corner to resize.");
        f.float(ui, "Size", &["notes", "scale"], 0.5..=3.0, 1.0, "Overall scale on top of the screen's DPI.");
    });
    ui.add_space(10.0);
    if ui.button("+ New note").clicked() {
        let p = crate::notes::path(cfg_path);
        if let Ok(mut file) = crate::notes::load(&p) {
            let offset = (file.notes.len() as f32) * 28.0;
            let id = file.add_note(64.0 + offset, 64.0 + offset).id;
            let _ = crate::notes::save(&p, &file);
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).arg("--edit-note").arg(id.to_string()).arg(cfg_path).spawn();
            }
        }
    }
}

fn page_piano(ui: &mut egui::Ui, f: &mut Form) {
    heading(ui, "Piano", "The keyboard at the bottom of the screen (Ctrl+Alt+P).");
    let mut notes = Vec::new();
    for oct in 1..=7 {
        for n in ["C", "D", "E", "F", "G", "A", "B"] {
            notes.push(format!("{n}{oct}"));
        }
    }
    notes.push("C8".into());
    grid(ui, "piano", |ui| {
        f.check(ui, "Show the piano tab", &["piano", "enabled"], true, "");
        f.check(ui, "Start open", &["piano", "open"], false, "");
        f.choice(ui, "Lowest key", &["piano", "low"], &notes, "C3", "");
        f.choice(ui, "Highest key", &["piano", "high"], &notes, "C6", "");
        f.float(ui, "Volume", &["piano", "volume"], 0.0..=1.0, 1.0, "");
        f.float(ui, "Size", &["piano", "scale"], 0.5..=3.0, 1.0, "");
        f.int(ui, "Margin", &["piano", "margin"], 0..=200, 12, "Distance from the bottom of the screen.");
        f.int(ui, "Screen", &["piano", "monitor"], 0..=8, 0, "Which monitor (0 = first).");
        f.file(ui, "Sheet at start", &["piano", "sheet"], Some(("Piano sheet", &["txt"])), "Loaded when the wallpaper starts.");
        f.file(ui, "Recorded notes", &["piano", "samples"], None, "Folder of <note>.wav recordings. Empty = the piano-samples folder next to rwall.");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_keeps_a_backup_and_undo_brings_it_back() {
        let dir = std::env::temp_dir().join(format!("rwall-reset-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wallpaper.toml");
        let mine = "fps = 12   # mine\n\n[presets.my_cloudy]\namount = 160\n";
        std::fs::write(&path, mine).unwrap();

        let mut app = App::new(path.clone(), mine.parse().unwrap());
        app.reset_all();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), config::TEMPLATE);
        assert_eq!(std::fs::read_to_string(app.backup_path()).unwrap(), mine);
        assert!(app.can_undo_reset);

        app.undo_reset();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), mine);
        assert_eq!(get_f(&app.doc, &["fps"]), Some(12.0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn edits_keep_comments() {
        let mut doc: DocumentMut = "fps = 20   # biggest GPU lever\n".parse().unwrap();
        set(&mut doc, &["fps"], 30i64);
        set(&mut doc, &["tone", "storm", "highlights"], -70i64);
        let s = doc.to_string();
        assert!(s.contains("fps = 30   # biggest GPU lever"), "{s}");
        assert!(s.contains("[tone.storm]") && s.contains("highlights = -70"), "{s}");
    }
}

#[cfg(test)]
mod looks_tests {
    use super::*;

    #[test]
    fn a_tweak_keeps_the_rest_of_a_built_in_look() {
        let root: toml::Table = "[presets.rain]\namount = 900\n".parse().unwrap();
        let rain = config::find_preset(&root, "rain").unwrap();
        assert_eq!(rain["amount"].as_integer(), Some(900)); // your change
        assert_eq!(rain["particles"].as_str(), Some("rain")); // the built-in rest
        // your own preset with a new name still works alone
        let root: toml::Table = "[presets.mine]\namount = 5\n".parse().unwrap();
        assert_eq!(config::find_preset(&root, "mine").unwrap().len(), 1);
    }

    #[test]
    fn new_sections_have_no_empty_parent_header() {
        let mut doc: DocumentMut = "fps = 20\n".parse().unwrap();
        set(&mut doc, &["presets", "rain", "amount"], 900i64);
        let s = doc.to_string();
        assert!(s.contains("[presets.rain]") && !s.contains("[presets]\n"), "{s}");
        let t: toml::Table = s.parse().unwrap();
        assert_eq!(t["presets"]["rain"]["amount"].as_integer(), Some(900));
    }
}


#[cfg(test)]
mod scene_tests {
    use super::*;

    fn doc(s: &str) -> DocumentMut {
        s.parse().unwrap()
    }

    #[test]
    fn first_new_scene_keeps_your_pictures() {
        let mut d = doc("[images]\nmode = \"auto\"\nday = 'a-day.png'\nnight = 'a-night.png'\n");
        let name = new_scene(&mut d);
        assert_eq!(name, "Scene 2");
        assert_eq!(scene_names(&d), vec!["My pictures".to_string(), "Scene 2".into()]);
        assert_eq!(get_s(&d, &["scenes", "My pictures", "day"]).as_deref(), Some("a-day.png"));
        assert!(get(&d, &["images", "day"]).is_none()); // moved, not copied
        assert_eq!(get_s(&d, &["images", "mode"]).as_deref(), Some("auto")); // other settings stay
        assert_eq!(active_scene(&d).as_deref(), Some("Scene 2"));
        // with nothing to keep, the first scene is just "Scene 1"
        let mut e = doc("[images]\n");
        assert_eq!(new_scene(&mut e), "Scene 1");
        assert_eq!(scene_names(&e).len(), 1);
    }

    #[test]
    fn rename_duplicate_delete() {
        let mut d = doc("[images]\nscene = \"A\"\n\n[scenes.A]\nday = 'a.png'\n\n[scenes.B]\nday = 'b.png'\n");
        rename_scene(&mut d, "A", "Snowy night").unwrap();
        assert_eq!(active_scene(&d).as_deref(), Some("Snowy night"));
        assert_eq!(get_s(&d, &["scenes", "Snowy night", "day"]).as_deref(), Some("a.png"));
        assert!(rename_scene(&mut d, "Snowy night", "B").is_err());
        assert!(rename_scene(&mut d, "Snowy night", "  ").is_err());
        let copy = duplicate_scene(&mut d, "Snowy night").unwrap();
        assert_eq!(copy, "Snowy night copy");
        assert_eq!(get_s(&d, &["scenes", &copy, "day"]).as_deref(), Some("a.png"));
        assert_eq!(active_scene(&d).as_deref(), Some("Snowy night copy"));
        delete_scene(&mut d, "Snowy night copy");
        assert_eq!(active_scene(&d).as_deref(), Some("B")); // shows another one
        delete_scene(&mut d, "B");
        delete_scene(&mut d, "Snowy night");
        assert!(scene_names(&d).is_empty() && active_scene(&d).is_none());
        // the file stays valid TOML with a quoted key for a name with a space
        let _: toml::Table = d.to_string().parse().unwrap();
    }

    #[test]
    fn the_wallpaper_shows_the_chosen_scene() {
        let dir = std::env::temp_dir().join(format!("rwall-scene-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wallpaper.toml");
        let text = "[images]\nscene = \"Snowy night\"\nday = 'old.png'\n\n[scenes.Cottage]\nday = 'cottage.png'\n\n[scenes.\"Snowy night\"]\nday = 'snow.png'\nnight = 'snow-night.png'\n";
        std::fs::write(&path, text).unwrap();
        let s = config::load(&path, None).unwrap();
        assert_eq!(s.images.day.unwrap().file_name().unwrap(), "snow.png");
        assert_eq!(s.images.night.unwrap().file_name().unwrap(), "snow-night.png");
        // no (or an unknown) scene: the pictures in [images] are used, as before
        std::fs::write(&path, "[images]\nscene = \"Gone\"\nday = 'old.png'\n").unwrap();
        assert_eq!(config::load(&path, None).unwrap().images.day.unwrap().file_name().unwrap(), "old.png");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod default_scene_tests {
    use super::*;

    #[test]
    fn a_fresh_install_shows_the_bundled_scene() {
        let dir = std::env::temp_dir().join(format!("rwall-default-scene-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wallpaper.toml");
        std::fs::write(&path, config::TEMPLATE).unwrap();
        let s = config::load(&path, None).unwrap();
        // relative to the settings file, which sits next to rwall.exe once installed
        assert_eq!(s.images.day.unwrap(), dir.join("default-pictures").join("retro-day.jpg"));
        assert_eq!(s.images.night.unwrap(), dir.join("default-pictures").join("retro-night.jpg"));
        // with its mask, so the ponds, waterfall and trees move from the start
        assert_eq!(s.images.mask.unwrap(), dir.join("default-pictures").join("retro-mask.png"));
        let doc: DocumentMut = config::TEMPLATE.parse().unwrap();
        assert_eq!(active_scene(&doc).as_deref(), Some("Retro"));
        // and the installer has those pictures to ship
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("default-pictures");
        for k in ["day", "dawn", "dusk", "night"] {
            assert!(shipped.join(format!("retro-{k}.jpg")).exists(), "missing retro-{k}.jpg");
        }
        assert!(shipped.join("retro-mask.png").exists(), "missing retro-mask.png");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
