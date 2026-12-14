//! Lightweight editor window for interactive api-5 widgets (`rwall.exe --edit-widget <id> [wallpaper.toml]`).
//! Edits the widget instance's sandboxed store file (`widgets-data/<id>.txt`), which uses a simple
//! human-readable text format:
//!   title: My Note
//!   color: amber
//!   ---
//!   Normal text lines...
//!   - [ ] Unchecked todo
//!   - [x] Checked todo
//! Changes auto-save so the running wallpaper redraws the widget live.
use crate::widgetpack;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    pub title: String,
    pub color: String,
    pub text: String,
    pub todos: Vec<Todo>,
}

const COLORS: &[(&str, &str, [u8; 3])] = &[
    ("amber", "Amber", [246, 196, 83]),
    ("slate", "Slate", [163, 189, 219]),
    ("sage", "Sage", [110, 231, 160]),
    ("sky", "Sky", [96, 184, 255]),
    ("rose", "Rose", [251, 141, 160]),
    ("lavender", "Lavender", [183, 148, 244]),
];

/// Sandboxed data file for widget instance `id`: `widgets-data/<clean_id>.txt` next to `wallpaper.toml`.
pub fn store_path(cfg_path: &Path, instance_id: &str) -> PathBuf {
    let dir = cfg_path.parent().unwrap_or(Path::new(".")).join("widgets-data");
    dir.join(format!("{}.txt", widgetpack::clean_id(instance_id)))
}

pub fn parse(raw: &str) -> Doc {
    let mut title = String::from("Note");
    let mut color = String::from("amber");
    let body = if let Some((head, rest)) = raw.split_once("\n---\n") {
        for line in head.lines() {
            if let Some(v) = line.strip_prefix("title:") {
                title = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("color:") {
                let c = v.trim().to_ascii_lowercase();
                if COLORS.iter().any(|(id, _, _)| *id == c) {
                    color = c;
                }
            }
        }
        rest
    } else if let Some(rest) = raw.strip_prefix("---\n") {
        rest
    } else {
        raw
    };

    let mut text_lines = Vec::new();
    let mut todos = Vec::new();
    for line in body.lines() {
        let l = line.trim_end_matches('\r');
        if let Some(t) = l.strip_prefix("- [ ] ") {
            todos.push(Todo { text: t.to_string(), done: false });
        } else if let Some(t) = l.strip_prefix("- [x] ").or_else(|| l.strip_prefix("- [X] ")) {
            todos.push(Todo { text: t.to_string(), done: true });
        } else {
            text_lines.push(l);
        }
    }
    // Trim trailing blank lines from text section
    while text_lines.last().is_some_and(|l| l.is_empty()) {
        text_lines.pop();
    }
    Doc { title, color, text: text_lines.join("\n"), todos }
}

pub fn format(doc: &Doc) -> String {
    let mut out = String::new();
    out.push_str("title: ");
    out.push_str(doc.title.replace(['\r', '\n'], " ").trim());
    out.push('\n');
    out.push_str("color: ");
    out.push_str(doc.color.trim());
    out.push_str("\n---\n");
    if !doc.text.is_empty() {
        out.push_str(&doc.text.replace("\r\n", "\n"));
        if !doc.text.ends_with('\n') {
            out.push('\n');
        }
    }
    for t in &doc.todos {
        out.push_str(if t.done { "- [x] " } else { "- [ ] " });
        out.push_str(&t.text.replace(['\r', '\n'], " "));
        out.push('\n');
    }
    out
}

pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    if std::fs::rename(&tmp, path).is_err() {
        std::fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(())
}

pub fn run(cfg_path: PathBuf, instance_id: String, pos: Option<(f32, f32)>) -> Result<(), String> {
    let path = store_path(&cfg_path, &instance_id);
    let doc = match std::fs::read_to_string(&path) {
        Ok(s) if !s.trim().is_empty() => parse(&s),
        _ => Doc { title: "Note".into(), color: "amber".into(), text: String::new(), todos: Vec::new() },
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("Edit — {}", if doc.title.trim().is_empty() { "Note" } else { doc.title.trim() }))
        .with_inner_size([380.0, 500.0])
        .with_min_inner_size([300.0, 340.0]);
    if let Some((x, y)) = pos.filter(|(x, y)| x.is_finite() && y.is_finite() && *x >= 0.0 && *y >= 0.0) {
        viewport = viewport.with_position([x + 24.0, y + 24.0]);
    }

    let opts = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let app = EditorApp { path, doc, new_todo: String::new(), dirty_at: None, status: String::new() };
    eframe::run_native("rwall widget editor", opts, Box::new(|cc| {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Ok(Box::new(app))
    }))
    .map_err(|e| e.to_string())
}

struct EditorApp {
    path: PathBuf,
    doc: Doc,
    new_todo: String,
    dirty_at: Option<Instant>,
    status: String,
}

impl EditorApp {
    fn mark_dirty(&mut self) {
        self.dirty_at = Some(Instant::now());
    }

    fn save_now(&mut self) {
        self.dirty_at = None;
        let text = format(&self.doc);
        match write_atomic(&self.path, &text) {
            Ok(()) => self.status.clear(),
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(t) = self.dirty_at {
            if t.elapsed() >= Duration::from_millis(200) {
                self.save_now();
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.save_now();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if !self.status.is_empty() {
                    ui.label(egui::RichText::new(&self.status).small().weak());
                } else if self.dirty_at.is_some() {
                    ui.label(egui::RichText::new("Saving…").small().weak());
                } else {
                    ui.label(egui::RichText::new("Saved").small().weak());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Done").clicked() {
                        self.save_now();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Title");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.doc.title)
                        .hint_text("Note title")
                        .desired_width(f32::INFINITY),
                );
                if resp.changed() {
                    self.mark_dirty();
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Colour");
                for &(id, label, rgb) in COLORS {
                    let selected = self.doc.color == id;
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                    let painter = ui.painter();
                    painter.circle_filled(rect.center(), 8.0, egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                    if selected {
                        painter.circle_stroke(rect.center(), 9.5, egui::Stroke::new(2.0_f32, egui::Color32::WHITE));
                    }
                    if resp.on_hover_text(label).clicked() {
                        self.doc.color = id.to_string();
                        self.mark_dirty();
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                ui.label(egui::RichText::new("Text").strong());
                ui.add_space(2.0);
                let text_resp = ui.add(
                    egui::TextEdit::multiline(&mut self.doc.text)
                        .hint_text("Write a note…")
                        .desired_rows(5)
                        .desired_width(f32::INFINITY),
                );
                if text_resp.changed() {
                    self.mark_dirty();
                }

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    let done = self.doc.todos.iter().filter(|t| t.done).count();
                    let header = if self.doc.todos.is_empty() {
                        "Todo list".to_string()
                    } else {
                        format!("Todo list ({done}/{})", self.doc.todos.len())
                    };
                    ui.label(egui::RichText::new(header).strong());
                    if done > 0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Clear done").clicked() {
                                self.doc.todos.retain(|t| !t.done);
                                self.mark_dirty();
                            }
                        });
                    }
                });
                ui.add_space(4.0);

                let mut remove_idx: Option<usize> = None;
                let mut todos_changed = false;
                for (i, item) in self.doc.todos.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut item.done, "").changed() {
                            todos_changed = true;
                        }
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut item.text)
                                .desired_width(ui.available_width() - 28.0),
                        );
                        if resp.changed() {
                            todos_changed = true;
                        }
                        if ui.small_button("×").on_hover_text("Remove item").clicked() {
                            remove_idx = Some(i);
                        }
                    });
                }
                if let Some(i) = remove_idx {
                    self.doc.todos.remove(i);
                    todos_changed = true;
                }
                if todos_changed {
                    self.mark_dirty();
                }

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut self.new_todo)
                            .hint_text("Add a todo item…")
                            .desired_width(ui.available_width() - 56.0),
                    );
                    let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let add_clicked = ui.button("+ Add").clicked();
                    if (enter || add_clicked) && !self.new_todo.trim().is_empty() {
                        self.doc.todos.push(Todo {
                            text: self.new_todo.trim().to_string(),
                            done: false,
                        });
                        self.new_todo.clear();
                        self.mark_dirty();
                        if enter {
                            input.request_focus();
                        }
                    }
                });
            });
        });
    }

    fn on_exit(&mut self) {
        self.save_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format_round_trip() {
        let doc = Doc {
            title: "Today".into(),
            color: "sky".into(),
            text: "Line one\nLine two".into(),
            todos: vec![
                Todo { text: "Buy coffee".into(), done: false },
                Todo { text: "Ship notes widget".into(), done: true },
            ],
        };
        let encoded = format(&doc);
        assert_eq!(parse(&encoded), doc);
    }
}
