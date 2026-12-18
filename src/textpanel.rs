// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Text to Object on screen: the prompt bar in the Pieces tab, the Text to Object window with
//! its live picture and recipe, the Build Keywords guide, and the generated objects in the
//! library. The generator itself is the `stagecraft-objectgen` crate; what happens to the
//! finished object is in `textobj.rs`.

use crate::app::*;
use crate::library;
use crate::math::*;
use crate::model::*;
use crate::panels::*;
use crate::raster;
use crate::scene::*;
use crate::textobj;
use egui::{Color32, RichText, Ui};
use stagecraft_objectgen as gen;
use crate::recipepanel::recipe_editor;
use stagecraft_objectgen::{keywords, Recipe, Tag};

/// Text colours that read well in the dark and the light theme.
fn amber(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(230, 170, 70) } else { Color32::from_rgb(160, 92, 10) }
}
fn green(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(30, 110, 40) }
}
fn grey(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(150, 150, 150) } else { Color32::from_rgb(90, 90, 90) }
}

/// What is in the Text to Object prompt and window.
#[derive(Default)]
pub struct TextPanel {
    pub open: bool,
    pub prompt: String,
    /// The prompt the recipe was read from.
    read: String,
    pub recipe: Option<Recipe>,
    error: String,
    notes: Vec<String>,
    ignored: Vec<String>,
    /// The words are about the stage (a compound unit, or an order): what will happen.
    pub stage: Option<String>,
    /// Show the Build Keywords guide.
    pub keywords: bool,
    filter: String,
    /// Show only this sort of object in the library.
    tag: Option<Tag>,
    /// Changing a piece on stage (its id), or an object in the library (its number).
    pub piece: Option<u32>,
    pub lib: Option<usize>,
    /// Put it where the stage was last clicked, instead of a clear spot.
    at_point: bool,
    yaw: f32,
    preview: Option<(u64, egui::TextureHandle)>,
}

impl TextPanel {
    /// Open an object to change it.
    pub fn load(&mut self, r: &Recipe) {
        self.prompt = r.prompt.clone();
        self.read = r.prompt.clone();
        self.recipe = Some(r.clone());
        self.error.clear();
        self.notes.clear();
        self.ignored.clear();
    }
    /// Start a new object from words.
    pub fn say(&mut self, prompt: &str, feet: bool) {
        self.prompt = prompt.to_string();
        self.refresh(feet);
    }
    /// Read the prompt again if it has changed.
    pub fn refresh(&mut self, feet: bool) {
        if self.read == self.prompt {
            return;
        }
        self.read = self.prompt.clone();
        self.error.clear();
        self.notes.clear();
        self.ignored.clear();
        self.recipe = None;
        self.stage = crate::stagewords::about(&self.prompt, if feet { 0.3048 } else { 1.0 });
        if self.stage.is_some() {
            return;
        }
        if self.prompt.trim().is_empty() {
            return;
        }
        match gen::parse(&self.prompt, &gen::ParseOptions { unit: if feet { 0.3048 } else { 1.0 } }) {
            Ok(p) => {
                self.recipe = Some(p.recipe);
                self.notes = p.notes;
                self.ignored = p.ignored;
            }
            Err(e) => self.error = e,
        }
    }
    fn insert(&mut self, w: &str) {
        if !self.prompt.is_empty() && !self.prompt.ends_with(' ') {
            self.prompt.push(' ');
        }
        self.prompt.push_str(w);
    }
    fn new_object(&mut self) {
        self.piece = None;
        self.lib = None;
    }
}

/// A picture of an object, seen from the front and to one side.
pub fn picture(it: &LibItem, yaw: f32, w: usize, h: usize) -> egui::ColorImage {
    let p = library::make_piece(it, 0, [0.0; 3]);
    let mut g = raster::Geo::default();
    piece_geo(&mut g, &p, V3::ZERO, 0.0, OBJ_PIECE, false);
    let r = v3(p.size[0], p.size[1], p.size[2]).len().max(0.1) * 0.5;
    let target = v3(0.0, p.size[1] * 0.5, 0.0);
    let o = Orbit { target, yaw, pitch: 16.0, dist: r / (15f32.to_radians().sin()) * 1.06, fov: 30.0, ortho: false, ortho_h: 10.0 };
    let st = raster::Settings { work_mode: true, grid: false, grid_step: 1.0, selected: 0, flagged: Vec::new(), house_lights: 1.0, show_beams: false, outlines: true, haze: 0.0, plan: false };
    let mut fb = raster::Frame::new();
    raster::render(&g, &o.cam(), &st, w, h, &mut fb);
    egui::ColorImage { size: [fb.w, fb.h], source_size: egui::vec2(fb.w as f32, fb.h as f32), pixels: fb.color }
}

/// Changes whenever the object looks different.
fn look_key(it: &LibItem, extra: u32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    extra.hash(&mut h);
    it.color.hash(&mut h);
    (it.material as u8).hash(&mut h);
    for p in &it.parts {
        for f in p.offset.iter().chain(p.size.iter()).chain([p.rot, p.hinge.as_ref().map(|h| h.open_deg).unwrap_or(0.0)].iter()) {
            f.to_bits().hash(&mut h);
        }
        p.color.hash(&mut h);
        format!("{:?}", p.shape).hash(&mut h);
    }
    h.finish()
}

impl App {
    /// A small picture of a library object.
    pub fn thumb(&mut self, ctx: &egui::Context, it: &LibItem) -> egui::TextureId {
        let key = look_key(it, 0);
        if self.thumbs.len() > 300 {
            self.thumbs.clear();
        }
        self.thumbs.entry(key).or_insert_with(|| ctx.load_texture(format!("thumb{key}"), picture(it, 28.0, 144, 108), egui::TextureOptions::LINEAR)).id()
    }

    // ------------------------------------------------------------------ building

    /// Build what the prompt says: keep it in the library and put one on the stage.
    pub fn build_from_text(&mut self, now: f64) {
        if self.show_rt.show_mode {
            self.notify("Show Mode: switch to Edit Mode to build things", now);
            return;
        }
        self.text.refresh(self.feet);
        if self.text.stage.is_some() {
            let words = self.text.prompt.clone();
            self.stage_words(&words, now);
            return;
        }
        let Some(mut r) = self.text.recipe.clone() else {
            let msg = if self.text.error.is_empty() { "Type what you want to build first".to_string() } else { self.text.error.clone() };
            self.notify(msg, now);
            return;
        };
        r.fit();
        if r.name.trim().is_empty() {
            r.name = r.auto_name();
        }
        self.history.commit(&self.project, "the last change");
        let i = textobj::keep(&mut self.project, textobj::item(&r), None);
        let it = self.project.custom_library[i].clone();
        let at = if self.text.at_point { self.stage_point } else { None };
        let idx = textobj::place(&mut self.project, &self.disp, &it, at);
        self.sel = OBJ_PIECE + idx as u32;
        self.history.commit(&self.project, &format!("build {}", it.name));
        self.shelve(&it);
        self.text.piece = self.state().pieces.get(idx).map(|p| p.id);
        self.text.lib = Some(i);
        self.notify(format!("Built “{}” – on the stage and in your library", it.name), now);
    }

    /// Put another copy of a library object on the stage.
    pub fn place_item(&mut self, it: &LibItem, now: f64) {
        self.history.commit(&self.project, "the last change");
        let idx = textobj::place(&mut self.project, &self.disp, it, None);
        self.sel = OBJ_PIECE + idx as u32;
        self.history.commit(&self.project, &format!("add {}", it.name));
        self.notify(format!("Added {} – drag it into place", it.name), now);
    }

    fn shelve(&mut self, it: &LibItem) {
        textobj::shelve(&mut self.shelf, it);
        self.save_shelf();
    }

    fn save_shelf(&mut self) {
        if !self.test_mode {
            if let Err(e) = textobj::save_shelf(&self.shelf) {
                self.show_rt.note(format!("Couldn't keep the object on this computer: {e}"));
            }
        }
    }

    /// Open a piece on stage in the Text to Object window.
    pub fn edit_piece_words(&mut self, idx: usize) {
        let Some((id, Some(r))) = self.state().pieces.get(idx).map(|p| (p.id, p.recipe.clone())) else { return };
        self.text.load(&r);
        self.text.piece = Some(id);
        self.text.lib = self.project.custom_library.iter().position(|x| x.recipe.as_ref().map(|q| q.name == r.name).unwrap_or(false));
        self.text.open = true;
    }

    // ------------------------------------------------------------------ prompt bar

    /// The prompt box. Enter builds; Shift+Enter starts a new line.
    fn prompt_box(&mut self, ui: &mut Ui, rows: usize, now: f64) {
        let shift_enter = egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter);
        let r = ui.add(
            egui::TextEdit::multiline(&mut self.text.prompt)
                .desired_rows(rows)
                .desired_width(f32::INFINITY)
                .return_key(shift_enter)
                .hint_text("e.g. a box 1m x 2m with a door in the front and a house style triangular roof"),
        );
        let enter = r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
        if self.text.prompt.trim().is_empty() {
            self.text.new_object();
        }
        self.text.refresh(self.feet);
        if enter {
            if self.text.recipe.is_some() {
                self.text.new_object();
            }
            let ok = self.text.recipe.is_some() || self.text.stage.is_some();
            self.build_from_text(now);
            if ok {
                // Give the keyboard back, so Ctrl+Z undoes the object and the arrows move it.
                ui.memory_mut(|m| m.surrender_focus(r.id));
            }
        }
    }

    /// What the prompt has been understood as, and what wasn't.
    fn prompt_status(&self, ui: &mut Ui) {
        let t = &self.text;
        if let Some(s) = &t.stage {
            let tone = green(ui);
            ui.label(RichText::new(format!("✔ {s}")).size(12.0).color(tone));
        }
        if !t.error.is_empty() {
            let tone = amber(ui);
            ui.label(RichText::new(&t.error).size(12.0).color(tone));
        } else if let Some(r) = &t.recipe {
            let (lo, hi) = gen::bounds(&gen::build(r));
            let f = |m: f32| fmt_len(m, self.feet);
            let tone = green(ui);
            ui.label(RichText::new(format!("✔ {} – {} wide × {} deep × {} high overall", r.name, f(hi[0] - lo[0]), f(hi[2] - lo[2]), f(hi[1] - lo[1]))).size(12.0).color(tone));
        }
        if !t.ignored.is_empty() {
            let tone = amber(ui);
            ui.label(RichText::new(format!("Words it doesn't know: {}", t.ignored.join(", "))).size(12.0).color(tone));
        }
        for n in &t.notes {
            let tone = grey(ui);
            ui.label(RichText::new(n).size(11.5).color(tone));
        }
    }

    /// Top of the Pieces tab.
    pub fn text_object_bar(&mut self, ui: &mut Ui, now: f64) {
        egui::Frame::group(ui.style()).stroke(egui::Stroke::new(1.0, ACCENT.gamma_multiply(0.6))).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("✨ Text to Object").size(15.0).strong().color(ACCENT));
                let tone = grey(ui);
            ui.label(RichText::new("say it, build it").size(11.0).color(tone));
            });
            self.prompt_box(ui, 2, now);
            ui.horizontal_wrapped(|ui| {
                let ready = self.text.recipe.is_some() || self.text.stage.is_some();
                if ui.add_enabled(ready, egui::Button::new(RichText::new("✨ Build it").strong())).on_hover_text("Build it, keep it in your library and put it on the stage (Enter)").clicked() {
                    self.text.new_object();
                    self.build_from_text(now);
                }
                if ui.button("⚙ Recipe…").on_hover_text("See a picture and the steps, and change sizes, doors, roof and colours first").clicked() {
                    self.text.open = true;
                }
                if ui.button("📖 Build Keywords").on_hover_text("Every word it understands, with examples to click").clicked() {
                    self.text.open = true;
                    self.text.keywords = true;
                }
            });
            self.prompt_status(ui);
        });
    }

    // ------------------------------------------------------------------ window

    pub fn text_object_window(&mut self, ctx: &egui::Context, now: f64) {
        if !self.text.open {
            return;
        }
        let mut open = true;
        let wide = if self.text.keywords { 840.0 } else { 560.0 };
        egui::Window::new("✨ Text to Object").id(egui::Id::unique(("text_object", self.text.keywords))).open(&mut open).default_width(wide).default_height(640.0).default_pos(egui::pos2(330.0, 110.0)).resizable(true).show(ctx, |ui| {
            if self.text.keywords {
                egui::Panel::right("t2o_keys").resizable(true).default_size(290.0).min_size(220.0).show(ui, |ui| {
                    egui::ScrollArea::vertical().id_salt("t2o_keys_scroll").auto_shrink([false, false]).show(ui, |ui| self.keywords_guide(ui));
                });
            }
            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("t2o_main").auto_shrink([false, false]).show(ui, |ui| self.text_object_body(ui, now));
            });
        });
        if !open {
            self.text.open = false;
        }
    }

    fn text_object_body(&mut self, ui: &mut Ui, now: f64) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Say what to build, in plain English").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.toggle_value(&mut self.text.keywords, "📖 Build Keywords");
            });
        });
        self.prompt_box(ui, 2, now);
        self.prompt_status(ui);
        ui.horizontal_wrapped(|ui| {
            let tone = grey(ui);
            ui.label(RichText::new("Try:").size(12.0).color(tone));
            for (e, short) in keywords::EXAMPLES.iter().zip(["Little house", "Curved wall", "Curved cyc", "Red curtain", "Tree & hedge"]) {
                if ui.small_button(short).on_hover_text(*e).clicked() {
                    self.text.new_object();
                    self.text.say(e, self.feet);
                }
            }
        });
        ui.separator();
        let Some(mut r) = self.text.recipe.clone() else {
            let tone = grey(ui);
            ui.label(RichText::new("A picture of your object and its build steps appear here as you type. Everything works offline.").color(tone));
            return;
        };
        let mut changed = false;
        let it = textobj::item(&r);
        let feet = self.feet;
        ui.horizontal_top(|ui| {
            // Live picture: drag it round.
            let key = look_key(&it, self.text.yaw.to_bits());
            if self.text.preview.as_ref().map(|p| p.0 != key).unwrap_or(true) {
                let img = picture(&it, 28.0 + self.text.yaw, 480, 400);
                let tex = ui.ctx().load_texture("t2o_preview", img, egui::TextureOptions::LINEAR);
                self.text.preview = Some((key, tex));
            }
            if let Some((_, tex)) = &self.text.preview {
                let resp = ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(264.0, 220.0)).corner_radius(6.0).sense(egui::Sense::drag())).on_hover_text("Drag to look round it");
                self.text.yaw -= resp.drag_delta().x * 0.6;
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    changed |= ui.add(egui::TextEdit::singleline(&mut r.name).desired_width(f32::INFINITY)).changed();
                });
                let tone = grey(ui);
            ui.label(RichText::new("Put it").size(12.0).color(tone));
                ui.radio_value(&mut self.text.at_point, false, "in a clear spot on the stage");
                ui.add_enabled_ui(self.stage_point.is_some(), |ui| {
                    ui.radio_value(&mut self.text.at_point, true, "where I last clicked on the stage").on_disabled_hover_text("Click a spot on the stage floor first");
                });
                ui.add_space(6.0);
                let edit = !self.show_rt.show_mode;
                let w = ui.available_width();
                let editing = self.text.piece.and_then(|id| self.state().pieces.iter().position(|p| p.id == id && p.recipe.is_some()));
                if let Some(i) = editing {
                    let name = self.state().pieces[i].name.clone();
                    if ui.add_enabled(edit, egui::Button::new(RichText::new("✔ Change the one on stage").strong()).min_size(egui::vec2(w, 28.0))).on_hover_text(format!("Rebuild “{name}” from this recipe, where it stands")).clicked() {
                        self.history.commit(&self.project, "the last change");
                        let mut q = r.clone();
                        q.fit();
                        let p = &mut self.state_mut().pieces[i];
                        p.name = q.name.clone();
                        textobj::apply_recipe(p, q);
                        self.history.commit(&self.project, &format!("change {name}"));
                        self.notify("Changed the one on stage", now);
                    }
                }
                let lib = self.text.lib.filter(|i| self.project.custom_library.get(*i).map(|x| x.recipe.is_some()).unwrap_or(false));
                if let Some(i) = lib {
                    let old = self.project.custom_library[i].name.clone();
                    if ui.add_enabled(edit, egui::Button::new("✔ Change it in the library").min_size(egui::vec2(w, 26.0))).on_hover_text(format!("Replace “{old}” in your library with this")).clicked() {
                        self.history.commit(&self.project, "the last change");
                        let mut q = r.clone();
                        q.fit();
                        let it = textobj::item(&q);
                        textobj::keep(&mut self.project, it.clone(), Some(i));
                        self.history.commit(&self.project, &format!("change {old} in the library"));
                        self.shelf.retain(|x| x.name != old);
                        self.shelve(&it);
                        self.notify(format!("“{}” changed in your library", it.name), now);
                    }
                }
                let label = if editing.is_some() || lib.is_some() { "✨ Build as a new object" } else { "✨ Build it" };
                if ui.add_enabled(edit, egui::Button::new(RichText::new(label).size(16.0).strong()).fill(Color32::from_rgb(150, 96, 30)).min_size(egui::vec2(w, 34.0))).on_hover_text("Keeps it in your library and puts it on the stage").clicked() {
                    self.build_from_text(now);
                }
            });
        });
        egui::CollapsingHeader::new(RichText::new("🔨 Build steps").strong()).default_open(true).show(ui, |ui| {
            for (i, s) in r.tool_steps(&|m| fmt_len(m, feet)).iter().enumerate() {
                ui.horizontal_top(|ui| {
                    ui.add_sized([20.0, 16.0], egui::Label::new(RichText::new(format!("{}.", i + 1)).color(grey(ui))));
                    ui.add_sized([70.0, 16.0], egui::Label::new(RichText::new(s.tool).strong().color(ACCENT)));
                    ui.add(egui::Label::new(&s.text).wrap());
                });
            }
        });
        egui::CollapsingHeader::new(RichText::new("⚙ Recipe – change anything").strong()).default_open(true).show(ui, |ui| {
            changed |= recipe_editor(ui, &mut r, feet);
        });
        if changed {
            self.text.notes = r.fit();
            self.text.recipe = Some(r);
        }
    }

    // ------------------------------------------------------------------ build keywords

    /// The Build Keywords guide: click a word to add it, or an example to try it.
    pub fn keywords_guide(&mut self, ui: &mut Ui) {
        heading(ui, "📖 Build Keywords");
        let tone = grey(ui);
            ui.label(RichText::new("Click a word to add it to your description. ▶ tries an example.").size(12.0).color(tone));
        ui.horizontal(|ui| {
            ui.label("🔍");
            ui.add(egui::TextEdit::singleline(&mut self.text.filter).hint_text("Find a word").desired_width(f32::INFINITY));
        });
        let q = self.text.filter.trim().to_lowercase();
        let mut insert: Option<&'static str> = None;
        let mut try_it: Option<&'static str> = None;
        if q.is_empty() {
            egui::CollapsingHeader::new(RichText::new("Ready to run").strong()).default_open(true).show(ui, |ui| {
                for e in keywords::EXAMPLES {
                    if ui.add(egui::Button::new(RichText::new(*e).size(12.5)).wrap().min_size(egui::vec2(ui.available_width(), 0.0))).clicked() {
                        try_it = Some(e);
                    }
                }
            });
        }
        for (n, c) in keywords::categories().iter().enumerate() {
            let words: Vec<&'static keywords::Keyword> = c.words.iter().filter(|k| k.matches(&q)).collect();
            if words.is_empty() {
                continue;
            }
            // Searching opens everything that matches.
            let open = if q.is_empty() { None } else { Some(true) };
            egui::CollapsingHeader::new(RichText::new(c.title).strong()).id_salt(("kw", n, q.is_empty())).default_open(n < 2).open(open).show(ui, |ui| {
                let tone = grey(ui);
            ui.label(RichText::new(c.intro).size(11.5).color(tone));
                for k in words {
                    ui.horizontal(|ui| {
                        if ui.small_button("▶").on_hover_text(format!("Try: {}", k.example)).clicked() {
                            try_it = Some(k.example.as_str());
                        }
                        if ui.button(RichText::new(k.word).strong()).on_hover_text(format!("Adds “{}”", k.insert)).clicked() {
                            insert = Some(k.insert);
                        }
                        ui.add(egui::Label::new(RichText::new(k.what).size(12.0)).wrap());
                    });
                    if !k.also.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.add_space(26.0);
                            ui.spacing_mut().item_spacing = egui::vec2(3.0, 2.0);
                            ui.label(RichText::new("or").size(11.0).color(tone));
                            for w in k.also {
                                if ui.add(egui::Button::new(RichText::new(*w).size(11.5)).small()).on_hover_text(format!("Adds “{w}”")).clicked() {
                                    insert = Some(w);
                                }
                            }
                        });
                    }
                }
            });
        }
        // The lighting library, effects and pyro: added from the Lights tab, not typed.
        let lib: Vec<&crate::fixtures::Model> = crate::fixtures::MODELS.iter().filter(|m| q.is_empty() || m.title().to_lowercase().contains(&q) || m.cat.label().to_lowercase().contains(&q)).collect();
        if !lib.is_empty() {
            let open = if q.is_empty() { None } else { Some(true) };
            egui::CollapsingHeader::new(RichText::new("Lighting, Effects & Pyrotechnics (Lights tab)").strong()).id_salt(("kwlib", q.is_empty())).default_open(false).open(open).show(ui, |ui| {
                let tone = grey(ui);
                ui.label(RichText::new("Add these from the Lighting library in the Lights tab. Fresnels and PCs take barn doors (turn all four, trim each door); floods have per-cell colour and level; effects and pyro fire on lighting cues, with colours as listed and optional safety zones.").size(11.5).color(tone));
                for cat in crate::fixtures::FixCat::ALL {
                    let here: Vec<&&crate::fixtures::Model> = lib.iter().filter(|m| m.cat == cat).collect();
                    if here.is_empty() {
                        continue;
                    }
                    ui.label(RichText::new(format!("{} {}", cat.icon(), cat.label())).strong());
                    for m in here {
                        let colours = m.device.map(|d| d.colours().join(", ")).unwrap_or_default();
                        let extra = match (m.barn, colours.is_empty()) {
                            (true, _) => " · barn doors".to_string(),
                            (_, false) => format!(" · {colours}"),
                            _ => String::new(),
                        };
                        ui.add(egui::Label::new(RichText::new(format!("   {}{extra}", m.title())).size(12.0)).wrap());
                    }
                }
            });
        }
        if let Some(w) = insert {
            self.text.open = true;
            self.text.insert(w);
            self.text.refresh(self.feet);
        }
        if let Some(e) = try_it {
            self.text.open = true;
            self.text.new_object();
            self.text.say(e, self.feet);
        }
    }

    // ------------------------------------------------------------------ library

    /// The generated objects, in the Pieces tab.
    pub fn generated_library(&mut self, ui: &mut Ui, now: f64) {
        let filter = self.lib_filter.to_lowercase();
        let list: Vec<(usize, LibItem)> = self.project.custom_library.iter().cloned().enumerate().filter(|(_, x)| x.recipe.is_some() && (filter.is_empty() || x.name.to_lowercase().contains(&filter))).collect();
        ui.label(RichText::new(textobj::CATEGORY).strong().color(Color32::from_gray(190)));
        if list.is_empty() {
            let tone = grey(ui);
            ui.label(RichText::new("Objects you make with Text to Object are kept here, ready for any scene or venue.").size(12.0).color(tone));
        }
        // Show one sort at a time.
        let tag_of = |x: &LibItem| x.recipe.as_ref().map(|r| r.tag());
        let tags: Vec<Tag> = Tag::ALL.into_iter().filter(|t| list.iter().any(|(_, x)| tag_of(x) == Some(*t))).collect();
        if self.text.tag.map(|t| !tags.contains(&t)).unwrap_or(false) {
            self.text.tag = None;
        }
        if tags.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.text.tag, None, "All");
                for t in &tags {
                    ui.selectable_value(&mut self.text.tag, Some(*t), t.label());
                }
            });
        }
        let mut act: Option<(usize, u8)> = None;
        let only = self.text.tag;
        for (i, it) in list.iter().filter(|(_, x)| only.is_none() || tag_of(x) == only) {
            let tex = self.thumb(ui.ctx(), it);
            ui.horizontal(|ui| {
                let tip = it.recipe.as_ref().map(|r| format!("“{}”\nClick to add it to the stage", r.prompt)).unwrap_or_default();
                if ui.add(egui::Image::new((tex, egui::vec2(72.0, 54.0))).corner_radius(4.0).sense(egui::Sense::click())).on_hover_text(&tip).clicked() {
                    act = Some((*i, 0));
                }
                ui.vertical(|ui| {
                    let mut name = it.name.clone();
                    if ui.add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY)).changed() {
                        self.project.custom_library[*i].name = name.clone();
                        if let Some(r) = self.project.custom_library[*i].recipe.as_mut() {
                            r.name = name;
                        }
                    }
                    let (lo, hi) = it.bounds();
                    let f = |k: usize| fmt_len(hi[k] - lo[k], self.feet);
                    let tone = grey(ui);
            ui.label(RichText::new(format!("{} × {} × {} high", f(0), f(2), f(1))).size(11.0).color(tone));
                    if let Some(t) = tag_of(it) {
                        let tone = amber(ui);
                        ui.label(RichText::new(format!("🏷 {}", t.label())).size(11.0).color(tone));
                    }
                    ui.horizontal(|ui| {
                        if ui.small_button("+ Add").on_hover_text(&tip).clicked() {
                            act = Some((*i, 0));
                        }
                        if ui.small_button("✏ Edit").on_hover_text("Change its words or recipe").clicked() {
                            act = Some((*i, 1));
                        }
                        if ui.small_button("⧉").on_hover_text("Duplicate").clicked() {
                            act = Some((*i, 2));
                        }
                        if ui.small_button("🗑").on_hover_text("Delete from the library (the ones on stage stay)").clicked() {
                            act = Some((*i, 3));
                        }
                    });
                });
            });
        }
        match act {
            Some((i, 0)) => {
                let it = self.project.custom_library[i].clone();
                self.place_item(&it, now);
            }
            Some((i, 1)) => {
                if let Some(r) = self.project.custom_library[i].recipe.clone() {
                    self.text.load(&r);
                    self.text.piece = None;
                    self.text.lib = Some(i);
                    self.text.open = true;
                }
            }
            Some((i, 2)) => {
                let it = self.project.custom_library[i].clone();
                textobj::keep(&mut self.project, it, None);
            }
            Some((i, _)) => {
                let gone = self.project.custom_library.remove(i);
                self.shelf.retain(|x| x.name != gone.name);
                self.save_shelf();
                self.text.lib = None;
                self.notify(format!("Deleted “{}” – Ctrl+Z brings it back", gone.name), now);
            }
            None => {}
        }
        // Objects made in other projects.
        let others: Vec<LibItem> = self.shelf.iter().filter(|x| !self.project.custom_library.iter().any(|y| y.name == x.name)).cloned().collect();
        if !others.is_empty() {
            egui::CollapsingHeader::new(RichText::new(format!("From your other projects ({})", others.len())).size(12.5)).default_open(false).show(ui, |ui| {
                for it in others {
                    let tex = self.thumb(ui.ctx(), &it);
                    ui.horizontal(|ui| {
                        ui.add(egui::Image::new((tex, egui::vec2(48.0, 36.0))).corner_radius(3.0));
                        ui.label(&it.name);
                        if ui.small_button("+ Add").on_hover_text("Add it to this project's library and the stage").clicked() {
                            textobj::keep(&mut self.project, it.clone(), None);
                            self.place_item(&it, now);
                        }
                        if ui.small_button("🗑").on_hover_text("Forget it").clicked() {
                            self.shelf.retain(|x| x.name != it.name);
                            self.save_shelf();
                        }
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contact sheets of everything in the lexicon, to look over by eye:
    /// `cargo test contact_sheets -- --ignored` (saved in target/sheets).
    #[test]
    #[ignore]
    fn contact_sheets() {
        let dir = std::path::Path::new("target/sheets");
        std::fs::create_dir_all(dir).unwrap();
        for (n, c) in keywords::categories().iter().enumerate() {
            let (w, h, cols) = (300usize, 250usize, 6usize);
            let list: Vec<&str> = c.words.iter().map(|k| k.example.as_str()).chain(if n == 0 { keywords::EXAMPLES } else { &[] }.iter().copied()).collect();
            let rows = list.len().div_ceil(cols);
            let mut sheet = image::RgbaImage::new((w * cols) as u32, (h * rows) as u32);
            for (i, s) in list.iter().enumerate() {
                let it = textobj::item(&gen::parse(s, &Default::default()).unwrap().recipe);
                let img = picture(&it, 28.0, w, h);
                for (k, p) in img.pixels.iter().enumerate() {
                    let (x, y) = ((i % cols) * w + k % w, (i / cols) * h + k / w);
                    sheet.put_pixel(x as u32, y as u32, image::Rgba(p.to_array()));
                }
                println!("{n}: row {} column {} = {s}", i / cols + 1, i % cols + 1);
            }
            sheet.save(dir.join(format!("{n}.png"))).unwrap();
        }
    }
}
