//! Lightweight note editor window (`rwall.exe --edit-note <id> [wallpaper.toml]`).
//! Opens as a normal focused window so you get full keyboard, IME, and copy/paste support.
//! Changes auto-save to `notes.json`, and the running wallpaper updates the note live.
use crate::notes::{self, Note, TodoItem, THEMES};
use eframe::egui;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub fn run(cfg_path: PathBuf, note_id: u64) -> Result<(), String> {
    let notes_path = notes::path(&cfg_path);
    let mut file = notes::load(&notes_path)?;
    let note = if let Some(n) = file.notes.iter().find(|n| n.id == note_id).cloned() {
        n
    } else {
        let n = file.add_note(80.0, 80.0).clone();
        notes::save(&notes_path, &file)?;
        n
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("Edit Note — {}", if note.title.trim().is_empty() { "Note" } else { note.title.trim() }))
        .with_inner_size([380.0, 500.0])
        .with_min_inner_size([300.0, 340.0]);
    if note.x.is_finite() && note.y.is_finite() && note.x >= 0.0 && note.y >= 0.0 {
        viewport = viewport.with_position([note.x + 24.0, note.y + 24.0]);
    }

    let opts = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let app = EditorApp {
        notes_path,
        note,
        new_todo: String::new(),
        dirty_at: None,
        status: String::new(),
        deleted: false,
    };
    eframe::run_native("rwall note editor", opts, Box::new(|cc| {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Ok(Box::new(app))
    }))
    .map_err(|e| e.to_string())
}

struct EditorApp {
    notes_path: PathBuf,
    note: Note,
    new_todo: String,
    dirty_at: Option<Instant>,
    status: String,
    deleted: bool,
}

impl EditorApp {
    fn mark_dirty(&mut self) {
        self.dirty_at = Some(Instant::now());
    }

    /// Save the edited content (`title`, `text`, `todos`, `color`) while preserving any live
    /// desktop move/resize (`x`, `y`, `w`, `h`) saved by the wallpaper process.
    fn save_now(&mut self) {
        if self.deleted {
            return;
        }
        self.dirty_at = None;
        let mut file = match notes::load(&self.notes_path) {
            Ok(f) => f,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        if let Some(existing) = file.notes.iter_mut().find(|n| n.id == self.note.id) {
            existing.title = self.note.title.clone();
            existing.text = self.note.text.clone();
            existing.todos = self.note.todos.clone();
            existing.color = self.note.color.clone();
        } else {
            file.notes.push(self.note.clone());
        }
        match notes::save(&self.notes_path, &file) {
            Ok(()) => self.status.clear(),
            Err(e) => self.status = e,
        }
    }

    fn create_new_note(&mut self) {
        self.save_now();
        let mut file = match notes::load(&self.notes_path) {
            Ok(f) => f,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let (x, y) = (self.note.x + 28.0, self.note.y + 28.0);
        let created = file.add_note(x, y).clone();
        if let Err(e) = notes::save(&self.notes_path, &file) {
            self.status = e;
            return;
        }
        self.note = created;
        self.new_todo.clear();
        self.status = "Created a new note".into();
    }

    fn delete_current_note(&mut self, ctx: &egui::Context) {
        if let Ok(mut file) = notes::load(&self.notes_path) {
            file.remove_note(self.note.id);
            let _ = notes::save(&self.notes_path, &file);
        }
        self.deleted = true;
        self.dirty_at = None;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn color32(rgba: [f32; 4]) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(
        (rgba[0] * 255.0).round() as u8,
        (rgba[1] * 255.0).round() as u8,
        (rgba[2] * 255.0).round() as u8,
        (rgba[3] * 255.0).round() as u8,
    )
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(t) = self.dirty_at {
            if t.elapsed() >= Duration::from_millis(220) {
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
                if ui.button("+ New note").clicked() {
                    self.create_new_note();
                }
                if ui.button("Delete").clicked() {
                    self.delete_current_note(ctx);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Done").clicked() {
                        self.save_now();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if !self.status.is_empty() {
                        ui.label(egui::RichText::new(&self.status).small().weak());
                    } else if self.dirty_at.is_some() {
                        ui.label(egui::RichText::new("Saving…").small().weak());
                    } else {
                        ui.label(egui::RichText::new("Saved").small().weak());
                    }
                });
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            // Title + color swatches
            ui.horizontal(|ui| {
                ui.label("Title");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.note.title)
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
                for th in THEMES {
                    let selected = self.note.color == th.id;
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                    let painter = ui.painter();
                    painter.circle_filled(rect.center(), 8.0, color32(th.accent));
                    if selected {
                        painter.circle_stroke(rect.center(), 9.5, egui::Stroke::new(2.0_f32, egui::Color32::WHITE));
                    }
                    if resp.on_hover_text(th.label).clicked() {
                        self.note.color = th.id.to_string();
                        self.mark_dirty();
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                // Normal text section
                ui.label(egui::RichText::new("Text").strong());
                ui.add_space(2.0);
                let text_resp = ui.add(
                    egui::TextEdit::multiline(&mut self.note.text)
                        .hint_text("Write a note…")
                        .desired_rows(5)
                        .desired_width(f32::INFINITY),
                );
                if text_resp.changed() {
                    self.mark_dirty();
                }

                ui.add_space(12.0);

                // Todo list section
                ui.horizontal(|ui| {
                    let done = self.note.todos.iter().filter(|t| t.done).count();
                    let header = if self.note.todos.is_empty() {
                        "Todo list".to_string()
                    } else {
                        format!("Todo list ({done}/{})", self.note.todos.len())
                    };
                    ui.label(egui::RichText::new(header).strong());
                    if done > 0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Clear done").clicked() {
                                self.note.todos.retain(|t| !t.done);
                                self.mark_dirty();
                            }
                        });
                    }
                });
                ui.add_space(4.0);

                let mut remove_idx: Option<usize> = None;
                let mut todos_changed = false;
                for (i, item) in self.note.todos.iter_mut().enumerate() {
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
                    self.note.todos.remove(i);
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
                        self.note.todos.push(TodoItem {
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
