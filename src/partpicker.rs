// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The picture catalogue in Build Custom Piece: type a plain name ("spiral staircase"), or
//! look through the headings, and click a picture to add it.

use crate::textobj;
use crate::textpanel::picture;
use egui::{Color32, RichText, Sense, TextureHandle, Ui, Vec2};
use stagecraft_objectgen as gen;
use stagecraft_objectgen::lexicon::{Cat, Term, TERMS};

/// What's being looked for.
#[derive(Clone, Default)]
pub struct Picker {
    pub query: String,
    /// Which heading is open (None = everything).
    pub cat: Option<Cat>,
}

/// Does this thing match every word typed? Lower is better.
fn score(t: &Term, q: &str) -> Option<u32> {
    let names = t.words.join(" | ");
    let all = format!("{names} {}", t.what.to_lowercase());
    // "stairs" finds "staircase", and "arches" finds "arch".
    let stem = |w: &str| w.strip_suffix("cases").or(w.strip_suffix("case")).or(w.strip_suffix("es")).or(w.strip_suffix('s')).filter(|s| s.len() > 2).unwrap_or(w).to_string();
    if !q.split_whitespace().all(|w| all.contains(w) || all.contains(&stem(w))) {
        return None;
    }
    Some(if t.words.contains(&q) {
        0
    } else if t.words.iter().any(|w| w.starts_with(q)) {
        1
    } else if q.split_whitespace().all(|w| names.contains(w) || names.contains(&stem(w))) {
        2
    } else {
        3
    })
}

/// The things that match, best first.
pub fn found(p: &Picker) -> Vec<usize> {
    let q = p.query.trim().to_lowercase().replace(['-', '\''], " ").split_whitespace().filter(|w| !matches!(*w, "a" | "an" | "the")).collect::<Vec<_>>().join(" ");
    if q.is_empty() {
        return Cat::ALL.iter().filter(|c| p.cat.map(|x| x == **c).unwrap_or(true)).flat_map(|c| (0..TERMS.len()).filter(move |i| TERMS[*i].cat == *c)).collect();
    }
    let mut v: Vec<(u32, usize)> = TERMS.iter().enumerate().filter_map(|(i, t)| score(t, &q).map(|s| (s, i))).collect();
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

/// A small picture of a thing, drawn the first time it's seen (a couple each frame).
fn thumb(ui: &Ui, term: usize, left: &mut u32) -> Option<TextureHandle> {
    let id = egui::Id::unique(("part_thumb", term));
    if let Some(t) = ui.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    if *left == 0 {
        ui.ctx().request_repaint();
        return None;
    }
    *left -= 1;
    let r = gen::Recipe { prompt: String::new(), name: String::new(), units: vec![gen::Unit::of_term(term)], spot: None, mirror: [false; 3] };
    let t = ui.ctx().load_texture(format!("part{term}"), picture(&textobj::item(&r), 28.0, 172, 132), egui::TextureOptions::LINEAR);
    ui.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

impl Picker {
    /// Show it. Returns the parts to add.
    pub fn ui(&mut self, ui: &mut Ui, feet: bool) -> Vec<gen::Unit> {
        let mut add = Vec::new();
        let edit = ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("🔍 What do you need? spiral staircase, chimney, arch…").desired_width(f32::INFINITY));
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let typed = !self.query.trim().is_empty();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if ui.selectable_label(!typed && self.cat.is_none(), "Everything").clicked() {
                (self.cat, self.query) = (None, String::new());
            }
            for c in Cat::ALL {
                if ui.selectable_label(!typed && self.cat == Some(c), c.label()).clicked() {
                    (self.cat, self.query) = (Some(c), String::new());
                }
            }
        });
        ui.add_space(2.0);
        let list = found(self);
        if enter {
            if let Some(i) = list.first() {
                add.push(gen::Unit::of_term(*i));
            }
        }
        if list.is_empty() {
            // Not a name in the catalogue, but perhaps a description ("stone wall 4m wide").
            let q = self.query.trim().to_string();
            match gen::parse(&q, &gen::ParseOptions { unit: if feet { 0.3048 } else { 1.0 } }) {
                Ok(p) => {
                    if ui.button(format!("✨ Build “{q}”")).clicked() || enter {
                        add.extend(p.recipe.units);
                    }
                }
                Err(_) => {
                    ui.label(RichText::new("Nothing by that name. Try a simpler word, like stairs, window or roof.").color(Color32::from_rgb(230, 190, 120)));
                }
            }
        }
        let mut draws = 3;
        egui::ScrollArea::vertical().id_salt("part_picker").max_height(340.0).auto_shrink([false, true]).show(ui, |ui| {
            let gap = 6.0;
            let cols = ((ui.available_width() + gap) / 98.0).floor().max(1.0);
            let w = (ui.available_width() + gap) / cols - gap;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(gap);
                for i in list {
                    if let Some(u) = tile(ui, i, w, &mut draws) {
                        add.push(u);
                    }
                }
            });
        });
        add
    }
}

/// One picture with its name. Returns the thing if it was clicked.
fn tile(ui: &mut Ui, i: usize, w: f32, draws: &mut u32) -> Option<gen::Unit> {
    let t = &TERMS[i];
    let pic_h = w * 132.0 / 172.0;
    let (rect, r) = ui.allocate_exact_size(Vec2::new(w, pic_h + 34.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        let (fill, line) = if r.hovered() { (v.widgets.hovered.bg_fill, v.selection.stroke) } else { (v.extreme_bg_color, v.widgets.noninteractive.bg_stroke) };
        ui.painter().rect(rect, 5.0, fill, line, egui::StrokeKind::Inside);
        let pic = egui::Rect::from_min_size(rect.min, Vec2::new(w, pic_h)).shrink(2.0);
        if let Some(tex) = thumb(ui, i, draws) {
            ui.painter().image(tex.id(), pic, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        let g = ui.painter().layout(t.label.to_string(), egui::FontId::proportional(12.0), ui.visuals().strong_text_color(), w - 6.0);
        let at = egui::pos2(rect.center().x - g.size().x * 0.5, rect.min.y + pic_h + (34.0 - g.size().y) * 0.5);
        ui.painter().galley(at, g, Color32::WHITE);
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t.label));
    let clicked = r.clicked();
    r.on_hover_ui(|ui| {
        ui.label(RichText::new(t.what).strong());
        if t.words.len() > 1 {
            ui.label(format!("Also called: {}", t.words[1..].join(", ")));
        }
    });
    clicked.then(|| gen::Unit::of_term(i))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(q: &str) -> &'static str {
        found(&Picker { query: q.into(), cat: None }).first().map(|i| TERMS[*i].label).unwrap_or("nothing")
    }

    #[test]
    fn plain_names_find_the_right_part() {
        for (q, want) in [("spiral staircase", "Spiral stairs"), ("a spiral staircase", "Spiral stairs"), ("chimney", "Chimney"), ("Dutch door", "Stable door"), ("u-shaped stairs", "Switchback stairs"), ("bay window", "Bay window"), ("battlements", "Castle wall"), ("mansard", "Mansard roof"), ("greek column", "Doric column")] {
            assert_eq!(first(q), want, "{q}");
        }
        for q in ["stairs", "staircase", "arches", "columns", "door", "window", "roof", "fence", "tower"] {
            assert!(found(&Picker { query: q.into(), cat: None }).len() >= 4, "{q}");
        }
        assert!(found(&Picker { query: "zzz".into(), cat: None }).is_empty());
        for c in Cat::ALL {
            assert!(found(&Picker { query: String::new(), cat: Some(c) }).len() > 5, "{}", c.label());
        }
    }
}
