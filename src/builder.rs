// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The "Build Custom Piece" window: assemble a piece from simple blocks.

use crate::app::*;
use crate::assembly::{Assembly, Side};
use crate::library;
use crate::model::*;
use crate::panels::*;
use crate::scene::fmt_len;
use egui::{Color32, RichText};

impl App {
    pub fn open_builder(&mut self, item: Option<LibItem>) {
        let item = item.unwrap_or_else(|| LibItem {
            name: "My custom piece".into(),
            category: "Custom".into(),
            material: Material::PaintedWood,
            color: [176, 150, 120],
            parts: Vec::new(),
            template: None,
            recipe: None,
            assembly: None,
            structure: None,
            roof: None,
            practical: None,
            mirror: [false; 3],
        });
        self.builder = Some(Builder::new(item));
    }

    pub fn builder_window(&mut self, ctx: &egui::Context, now: f64) {
        let Some(mut b) = self.builder.take() else { return };
        let mut open = true;
        let mut close = false;
        let feet = self.feet;
        let mut result: Option<(LibItem, u8)> = None;
        let mut added: Option<String> = None;
        egui::Window::new("🛠 Build Custom Piece")
            .open(&mut open)
            .default_width(430.0)
            .default_pos(egui::pos2(330.0, 120.0))
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut b.item.name);
                });
                egui::ComboBox::from_label("Main material").selected_text(b.item.material.label()).show_ui(ui, |ui| {
                    for m in Material::ALL {
                        if ui.selectable_value(&mut b.item.material, m, m.label()).clicked() {
                            b.item.color = m.default_color();
                        }
                    }
                });
                color_edit(ui, "Main colour", &mut b.item.color);
                ui.checkbox(&mut b.preview_on_stage, "Preview live at centre stage");
                ui.separator();
                let n = b.made_of.loose.len() + b.made_of.elements.len();
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut b.show_parts, false, RichText::new("➕ Add a part").size(15.0));
                    ui.selectable_value(&mut b.show_parts, true, RichText::new(format!("🧱 What it's made of ({n})")).size(15.0));
                });
                ui.add_space(2.0);
                if b.show_parts {
                    if n == 0 {
                        ui.label("Nothing yet. Click ➕ Add a part, then a picture.");
                    }
                    egui::ScrollArea::vertical().id_salt("made_of").max_height(420.0).show(ui, |ui| {
                        elements_edit(ui, &mut b.made_of, feet);
                        loose_edit(ui, &mut b.made_of.loose, feet);
                    });
                } else {
                    for u in b.picker.ui(ui, feet) {
                        added = Some(u.label.clone());
                        b.made_of.add(u);
                    }
                    egui::CollapsingHeader::new("Or start from a plain shape").id_salt("plain_shapes").show(ui, |ui| plain_shapes(ui, &mut b.made_of.loose));
                }
                b.made_of.store(&mut b.item);
                if n > 0 {
                let (lo, hi) = b.item.bounds();
                ui.label(
                    RichText::new(format!("Overall: {} wide × {} deep × {} high", fmt_len(hi[0] - lo[0], feet), fmt_len(hi[2] - lo[2], feet), fmt_len(hi[1] - lo[1], feet)))
                        .color(Color32::from_rgb(150, 200, 240)),
                );
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let ok = !b.item.parts.is_empty();
                    if b.editing_piece.is_some() && ui.add_enabled(ok, egui::Button::new("✔ Update piece on stage")).clicked() {
                        result = Some((b.item.clone(), 3));
                    }
                    if ui.add_enabled(ok, egui::Button::new("+ Add to stage")).clicked() {
                        result = Some((b.item.clone(), 1));
                    }
                    if ui.add_enabled(ok, egui::Button::new("⭐ Save to my library")).clicked() {
                        result = Some((b.item.clone(), 2));
                    }
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        if let Some(a) = added {
            self.notify(format!("Added: {a}"), now);
        }
        if let Some((item, what)) = result {
            match what {
                1 => {
                    self.add_piece_from(&item);
                    self.notify(format!("Added '{}' to the stage", item.name), now);
                }
                2 => {
                    if let Some(i) = b.editing_lib.filter(|i| *i < self.project.custom_library.len()) {
                        self.project.custom_library[i] = item.clone();
                    } else {
                        self.project.custom_library.push(item.clone());
                        b.editing_lib = Some(self.project.custom_library.len() - 1);
                    }
                    self.notify(format!("Saved '{}' to My custom pieces", item.name), now);
                }
                _ => {
                    if let Some(id) = b.editing_piece {
                        let s = self.state_mut();
                        if let Some(p) = s.pieces.iter_mut().find(|p| p.id == id) {
                            let np = library::make_piece(&item, id, p.pos);
                            p.parts = np.parts;
                            p.base_size = np.base_size;
                            p.size = np.size;
                            p.name = item.name.clone();
                            p.material = item.material;
                            p.color = item.color;
                            p.template = item.template.clone();
                            // Changed by hand: no longer what its recipe says.
                            p.recipe = None;
                            p.assembly = np.assembly;
                            p.structure = None;
                        }
                        self.notify("Piece updated", now);
                    }
                }
            }
        }
        if open && !close {
            self.builder = Some(b);
        }
    }
}

/// The ready-made parts: each with its own sizes, colours and place.
fn elements_edit(ui: &mut egui::Ui, a: &mut Assembly, feet: bool) {
    let (mut dup, mut remove, mut put) = (None, None, None);
    let last = a.elements.len().saturating_sub(1);
    let only = a.elements.len() + a.loose.len() < 2;
    for (i, e) in a.elements.iter_mut().enumerate() {
        egui::CollapsingHeader::new(RichText::new(&e.unit.label).strong()).id_salt(("element", i)).default_open(i == last).show(ui, |ui| {
            ui.push_id(("element_edit", i), |ui| {
                if !only {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Put it:");
                        for (side, name) in Side::ALL {
                            if ui.small_button(name).clicked() {
                                put = Some((i, side));
                            }
                        }
                    });
                }
                deg_edit(ui, "Turn", &mut e.rot, -180.0, 180.0);
                if crate::recipepanel::unit_edit(ui, &mut e.unit, true, feet).0 {
                    e.fit();
                }
                egui::CollapsingHeader::new("Exact position").id_salt("exact").show(ui, |ui| {
                    len_edit(ui, "Across", &mut e.at[0], feet, -20.0, 20.0);
                    len_edit(ui, "Towards the audience", &mut e.at[2], feet, -20.0, 20.0);
                    len_edit(ui, "Raised by", &mut e.at[1], feet, -5.0, 20.0);
                });
                ui.horizontal(|ui| {
                    if ui.small_button("⧉ Another one").clicked() {
                        dup = Some(i);
                    }
                    if ui.small_button("🗑 Take it out").clicked() {
                        remove = Some(i);
                    }
                });
            });
        });
    }
    if let Some((i, side)) = put {
        if let Some(b) = a.others(Some(i)) {
            a.elements[i].put(side, b);
        }
    }
    if let Some(i) = dup {
        let mut e = a.elements[i].clone();
        if let Some(b) = a.others(None) {
            e.put(Side::Right, b);
        }
        a.elements.push(e);
    }
    if let Some(i) = remove {
        a.elements.remove(i);
    }
}

/// Buttons for the simple shapes.
fn plain_shapes(ui: &mut egui::Ui, loose: &mut Vec<Part>) {
    let mut add_part: Option<(Shape, [f32; 3], f32)> = None;
    let mut add_hinged: Option<(Shape, [f32; 3], i8, &str)> = None;
    ui.horizontal_wrapped(|ui| {
        if ui.button("▭ Box / flat").clicked() {
            add_part = Some((Shape::Box, [1.2, 2.4, 0.08], 0.0));
        }
        if ui.button("▬ Platform").clicked() {
            add_part = Some((Shape::Box, [2.4, 0.4, 1.2], 0.0));
        }
        if ui.button("◯ Column").clicked() {
            add_part = Some((Shape::Cylinder, [0.4, 2.6, 0.4], 0.0));
        }
        if ui.button("◢ Ramp").clicked() {
            add_part = Some((Shape::Ramp, [1.2, 0.5, 2.0], 0.0));
        }
        if ui.button("≡ Stairs").clicked() {
            add_part = Some((Shape::Stairs(4), [1.0, 0.8, 1.2], 0.0));
        }
        if ui.button("◸ Angled wall").clicked() {
            add_part = Some((Shape::Box, [2.0, 2.7, 0.08], 30.0));
        }
        if ui.button("⌒ Arch top").clicked() {
            add_part = Some((Shape::ArchTop, [1.5, 0.75, 0.3], 0.0));
        }
        if ui.button("● Sphere / rock").clicked() {
            add_part = Some((Shape::Sphere, [1.0, 0.8, 1.0], 0.0));
        }
        if ui.button("▲ Cone").clicked() {
            add_part = Some((Shape::Cone, [0.6, 0.8, 0.6], 0.0));
        }
        if ui.button("⌂ Gable roof").on_hover_text("Two slopes meeting at a ridge, like a house").clicked() {
            add_part = Some((Shape::GableShell(0.88), [1.6, 0.7, 1.6], 0.0));
        }
        if ui.button("🚪 Door leaf").on_hover_text("A hinged panel that swings open and shut").clicked() {
            add_hinged = Some((Shape::Box, [0.9, 2.1, 0.04], -1, "Door"));
        }
        if ui.button("🗃 Lid / trapdoor").on_hover_text("A panel that lifts up about its back edge").clicked() {
            add_hinged = Some((Shape::Box, [0.8, 0.04, 0.6], 0, "Lid"));
        }
    });
    if let Some((shape, size, side, label)) = add_hinged {
        let n = loose.len() as f32;
        loose.push(Part {
            shape,
            offset: [n * 0.3, 0.0, 0.0],
            size,
            rot: 0.0,
            color: None,
            material: None,
            hinge: Some(Hinge { side, open_deg: 0.0, outwards: true, max_deg: 110.0, label: label.into(), pivot: None, slide: 0.0 }),
            opacity: 1.0,
            glow: 0.0,
            pattern: Default::default(),
            shine: None,
            paint: None,
        });
    }
    if let Some((shape, size, rot)) = add_part {
        let n = loose.len() as f32;
        loose.push(Part { shape, offset: [n * 0.3, 0.0, 0.0], size, rot, color: None, material: None, hinge: None, opacity: 1.0, glow: 0.0, pattern: Default::default(), shine: None, paint: None });
    }
}

/// The simple shapes in the piece.
fn loose_edit(ui: &mut egui::Ui, loose: &mut Vec<Part>, feet: bool) {
    let mut remove = None;
    let mut dup = None;
    let last = loose.len().saturating_sub(1);
    {
        for (i, p) in loose.iter_mut().enumerate() {
            egui::CollapsingHeader::new(format!("{}. {}", i + 1, p.shape.label())).id_salt(("part", i)).default_open(i == last).show(ui, |ui| {
                egui::ComboBox::from_id_salt(("shape", i)).selected_text(p.shape.label()).show_ui(ui, |ui| {
                    for s in [Shape::Box, Shape::Cylinder, Shape::Cone, Shape::Sphere, Shape::Ramp, Shape::Stairs(4), Shape::ArchTop, Shape::Gable, Shape::GableShell(0.88), Shape::Hip(0.5), Shape::Bevel(0.8, 0.8), Shape::Arc(0.95, 90.0), Shape::Dome(360.0), Shape::Vault(0.9), Shape::Taper(0.6), Shape::Roll, Shape::Drape(8.0), Shape::Leaves(120, 1), Shape::Rock(1)] {
                        let is = std::mem::discriminant(&p.shape) == std::mem::discriminant(&s);
                        if ui.selectable_label(is, s.label()).clicked() {
                            p.shape = s;
                        }
                    }
                });
                if let Shape::Stairs(n) = &mut p.shape {
                    ui.add(egui::Slider::new(n, 1..=20).text("Treads"));
                }
                len_edit(ui, "Width", &mut p.size[0], feet, 0.01, 20.0);
                len_edit(ui, "Depth", &mut p.size[2], feet, 0.005, 20.0);
                len_edit(ui, "Height", &mut p.size[1], feet, 0.005, 20.0);
                len_edit(ui, "Offset across", &mut p.offset[0], feet, -20.0, 20.0);
                len_edit(ui, "Offset up/downstage", &mut p.offset[2], feet, -20.0, 20.0);
                len_edit(ui, "Raised by", &mut p.offset[1], feet, -5.0, 20.0);
                deg_edit(ui, "Rotation", &mut p.rot, -180.0, 180.0);
                hinge_edit(ui, p, i);
                let mut own = p.color.is_some();
                if ui.checkbox(&mut own, "Own colour").changed() {
                    p.color = if own { Some([200, 200, 200]) } else { None };
                }
                if let Some(c) = &mut p.color {
                    color_edit(ui, "Colour", c);
                }
                ui.horizontal(|ui| {
                    if ui.small_button("⧉ Duplicate block").clicked() {
                        dup = Some(i);
                    }
                    if ui.small_button("🗑 Remove block").clicked() {
                        remove = Some(i);
                    }
                });
            });
        }
    }
    if let Some(i) = dup {
        let mut p = loose[i].clone();
        p.offset[0] += p.size[0];
        loose.push(p);
    }
    if let Some(i) = remove {
        loose.remove(i);
    }
}

/// Hinge settings of one block: none, or which edge it swings on and how far it is open.
fn hinge_edit(ui: &mut egui::Ui, p: &mut Part, i: usize) {
    let mut on = p.hinge.is_some();
    if ui.checkbox(&mut on, "Hinged (opens and shuts)").changed() {
        p.hinge = if on { Some(Hinge { side: -1, open_deg: 0.0, outwards: true, max_deg: 110.0, label: format!("Door {}", i + 1), pivot: None, slide: 0.0 }) } else { None };
    }
    if let Some(h) = p.hinge.as_mut() {
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut h.label);
        });
        ui.horizontal(|ui| {
            ui.label("Hinge on");
            ui.selectable_value(&mut h.side, -1, "Left edge");
            ui.selectable_value(&mut h.side, 1, "Right edge");
            ui.selectable_value(&mut h.side, 0, "Back edge (lid)");
        });
        if h.side != 0 {
            ui.checkbox(&mut h.outwards, "Opens towards the front");
        }
        ui.add(egui::Slider::new(&mut h.max_deg, 10.0..=180.0).suffix("°").text("Opens up to"));
        ui.add(egui::Slider::new(&mut h.open_deg, 0.0..=h.max_deg).suffix("°").text("Open now"));
    }
}
