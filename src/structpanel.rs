// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The structure editor in the inspector: size, roof, wheels, porch, parts, moving parts, cues.

use crate::app::*;
use crate::compound::*;
use crate::model::*;
use crate::panels::*;
use crate::scene::OBJ_PIECE;
use crate::structbuild;
use crate::structcue;
use egui::{Color32, RichText, Ui};

const GREY: Color32 = Color32::from_rgb(160, 160, 160);

impl App {
    /// Put a new structure on the stage and select it.
    pub fn add_structure(&mut self, now: f64) {
        let s = StageObject::starter();
        self.add_unit(s, now);
    }

    /// Put a unit on the stage in a clear spot and select it.
    pub fn add_unit(&mut self, mut s: StageObject, now: f64) {
        self.history.commit(&self.project, "the last change");
        let id = self.project.next_id;
        self.project.next_id += 1;
        s.id = format!("structure-{id}");
        let mut p = crate::library::make_piece(&s.item(), id, [0.0; 3]);
        let [x, z] = crate::textobj::clear_spot(&self.project, &self.disp, &p, [0.0, -self.project.venue.stage_depth * 0.45]);
        p.pos = [x, 0.0, z];
        structbuild::change(&mut p, s);
        self.state_mut().pieces.push(p);
        self.sel = OBJ_PIECE + (self.state().pieces.len() - 1) as u32;
        self.notify("Structure added. Change it on the right.", now);
    }

    /// Everything about a structure, in the inspector.
    pub fn structure_section(&mut self, ui: &mut Ui, idx: usize, now: f64) {
        let Some(p) = self.state().pieces.get(idx) else { return };
        let Some(mut s) = p.structure.as_deref().cloned() else { return };
        let before = s.clone();
        let feet = self.feet;
        let lights: Vec<(String, u32)> = self.state().lights.iter().map(|l| (l.name.clone(), l.dmx.channel)).collect();
        let (tx, tz) = (self.project.venue.stage_width() * 0.5, self.project.venue.stage_depth);

        if !s.joints.is_empty() {
            let open = s.is_open();
            if ui.add(egui::Button::new(RichText::new(if open { "🚪 Shut everything" } else { "🚪 Open everything" }).size(15.0))).on_hover_text("Key O").clicked() {
                s.toggle_open();
            }
            egui::CollapsingHeader::new(RichText::new("Moving parts").strong()).id_salt("st_joints").default_open(true).show(ui, |ui| {
                for j in &mut s.joints {
                    let (lo, hi) = j.range();
                    let mut v = j.current_value;
                    let slide = matches!(j.motion, JointMotion::LinearSlide { .. });
                    let sl = egui::Slider::new(&mut v, lo..=hi).text(j.label.as_str());
                    let sl = if slide { sl.suffix(" m").fixed_decimals(2) } else { sl.suffix("°").fixed_decimals(0) };
                    if ui.add(sl).changed() {
                        j.set(v);
                    }
                }
            });
        }
        egui::CollapsingHeader::new(RichText::new("Roof").strong()).id_salt("st_roof").default_open(true).show(ui, |ui| roof_edit(ui, &mut s.roof, feet));
        egui::CollapsingHeader::new(RichText::new("Body size").strong()).id_salt("st_size").default_open(true).show(ui, |ui| {
            let d = &mut s.dimensions;
            len_edit(ui, "Width", &mut d.width_m, feet, 0.3, 15.0);
            len_edit(ui, "Depth", &mut d.depth_m, feet, 0.3, 15.0);
            len_edit(ui, "Height", &mut d.height_m, feet, 0.3, 10.0);
        });
        egui::CollapsingHeader::new(RichText::new("Walls").strong()).id_salt("st_walls").show(ui, |ui| walls_edit(ui, &mut s, feet));
        egui::CollapsingHeader::new(RichText::new("Colours & patterns").strong()).id_salt("st_faces").show(ui, |ui| faces_edit(ui, &mut s));
        egui::CollapsingHeader::new(RichText::new("Wheels").strong()).id_salt("st_wheels").show(ui, |ui| wheels_edit(ui, &mut s, feet, (tx, tz)));
        egui::CollapsingHeader::new(RichText::new("Porch").strong()).id_salt("st_porch").show(ui, |ui| porch_edit(ui, &mut s, feet));
        egui::CollapsingHeader::new(RichText::new(format!("Doors, windows & lights ({})", s.parts.len())).strong()).id_salt("st_parts").show(ui, |ui| parts_edit(ui, &mut s, feet, &lights));
        if s != before {
            let p = &mut self.state_mut().pieces[idx];
            structbuild::change(p, s);
        }
        egui::CollapsingHeader::new(RichText::new("Move it on a cue").strong()).id_salt("st_cues").show(ui, |ui| self.structure_cues(ui, idx, now));
        if ui.small_button("📋 Copy its details").on_hover_text("Copies everything about it as JSON text").clicked() {
            if let Some(t) = self.state().pieces.get(idx).and_then(|p| serde_json::to_string_pretty(&StageObject::of_piece(p)).ok()) {
                ui.ctx().copy_text(t);
                self.notify("Copied", now);
            }
        }
        ui.separator();
    }

    pub fn structure_cues(&mut self, ui: &mut Ui, idx: usize, now: f64) {
        let Some(p) = self.state().pieces.get(idx).cloned() else { return };
        let s = p.structure.as_deref();
        let key = structcue::key(&p);
        let cues: Vec<(String, String)> = self.project.workspace.all_cues().iter().map(|c| (c.id.to_string(), c.label())).collect();
        ui.label(RichText::new("Put it where it should be and open what should be open, then pick the cue that takes it there.").size(11.5).color(GREY));
        ui.menu_button("+ Remember this for a cue…", |ui| {
            if cues.is_empty() {
                ui.label("There are no cues yet. Make one on the Show screen.");
            }
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (id, label) in &cues {
                    if ui.button(label).clicked() {
                        let t = structcue::record(&p, id);
                        self.project.structure_cues.retain(|x| !(x.cue_id == t.cue_id && x.structure_id == t.structure_id));
                        self.project.structure_cues.push(t);
                        self.notify(format!("{label} will move {} here", p.name), now);
                        ui.close();
                    }
                }
            });
        });
        let (mut gone, mut go) = (None, None);
        for (i, c) in self.project.structure_cues.iter_mut().enumerate().filter(|(_, c)| c.structure_id == key) {
            ui.push_id(("st_cue", i), |ui| {
                let name = cues.iter().find(|x| x.0 == c.cue_id).map(|x| x.1.as_str()).unwrap_or("(that cue was deleted)");
                ui.label(RichText::new(name).strong());
                ui.add(egui::Slider::new(&mut c.transition_sec, 0.0..=30.0).suffix(" s").fixed_decimals(1).text("takes"));
                if s.and_then(|s| s.caster_base.as_ref()).map(|b| b.enabled).unwrap_or(false) {
                    let mut lock = c.brakes_locked == Some(true);
                    if ui.checkbox(&mut lock, "Brakes on when it gets there").changed() {
                        c.brakes_locked = Some(lock);
                    }
                }
                ui.horizontal(|ui| {
                    if ui.small_button("▶ Try it").clicked() {
                        go = Some(c.clone());
                    }
                    if ui.small_button("⏺ Update to how it is now").clicked() {
                        let t = structcue::record(&p, &c.cue_id);
                        (c.position_m, c.rotation_y_deg, c.joint_targets) = (t.position_m, t.rotation_y_deg, t.joint_targets);
                    }
                    if ui.small_button("🗑").clicked() {
                        gone = Some(i);
                    }
                });
            });
        }
        if let Some(i) = gone {
            self.project.structure_cues.remove(i);
        }
        if let Some(c) = go {
            self.start_structure_move(&c, 0.0, now);
        }
        if self.show_rt.structs.contains_key(&key) && ui.button("↺ Back to the saved scene").clicked() {
            self.show_rt.structs.clear();
        }
    }
}

pub fn roof_edit(ui: &mut Ui, r: &mut RoofSpec, feet: bool) {
    let mut pick = None;
    ui.label(RichText::new("Suggested for this shape:").size(11.5).color(GREY));
    ui.horizontal_wrapped(|ui| {
        for g in &r.suggested_styles {
            if ui.selectable_label(r.active_style.same_kind(g.style), g.style.label()).on_hover_text(g.reason.as_str()).clicked() {
                pick = Some(g.style);
            }
        }
    });
    egui::ComboBox::from_label("Roof").selected_text(r.active_style.label()).width(170.0).show_ui(ui, |ui| {
        for k in RoofStyle::ALL {
            if ui.selectable_label(r.active_style.same_kind(k), k.label()).clicked() {
                pick = Some(k);
            }
        }
    });
    if let Some(k) = pick.filter(|k| !k.same_kind(r.active_style)) {
        r.active_style = k;
        r.pitch_deg = k.usual_pitch();
    }
    match &mut r.active_style {
        RoofStyle::FlatDeck { walkable, parapet } => {
            ui.checkbox(walkable, "Actors can stand on it");
            ui.checkbox(parapet, "Low wall round the edge");
        }
        RoofStyle::OpenTrussPergola => {}
        _ => {
            ui.add(egui::Slider::new(&mut r.pitch_deg, 3.0..=70.0).suffix("°").fixed_decimals(0).text("steepness"));
        }
    }
    len_edit(ui, "Overhang", &mut r.overhang_m, feet, 0.0, 1.5);
    if !matches!(r.active_style, RoofStyle::FlatDeck { .. } | RoofStyle::HipOrPyramid | RoofStyle::Mansard | RoofStyle::CurvedPagoda) {
        ui.checkbox(&mut r.ridge_along_width, "Turn it sideways");
    }
    surface_edit(ui, "Roof colour", &mut r.cladding);
}

fn surface_edit(ui: &mut Ui, label: &str, s: &mut SurfaceStyle) {
    let mut c = s.rgb();
    if color_edit(ui, label, &mut c) {
        s.set_rgb(c);
    }
    let cur = s.material();
    ui.push_id(label, |ui| {
        egui::ComboBox::from_id_salt("mat").selected_text(cur.label()).show_ui(ui, |ui| {
            for m in Material::ALL {
                if ui.selectable_label(m == cur, m.label()).clicked() {
                    s.material_preset = m.label().into();
                }
            }
        });
        pattern_pick(ui, &mut s.texture_pattern);
        egui::CollapsingHeader::new("Shine").id_salt("shine").show(ui, |ui| {
            let mut shine = 1.0 - s.roughness;
            if ui.add(egui::Slider::new(&mut shine, 0.0..=1.0).text("glossy")).changed() {
                s.roughness = 1.0 - shine;
            }
            ui.add(egui::Slider::new(&mut s.metallic, 0.0..=1.0).text("metallic"));
        });
    });
}

pub fn pattern_pick(ui: &mut Ui, p: &mut TexturePattern) {
    egui::ComboBox::from_id_salt("pattern").selected_text(format!("Pattern: {}", p.label())).show_ui(ui, |ui| {
        for (k, n) in TexturePattern::ALL {
            ui.selectable_value(p, k, n);
        }
    });
}

/// What each wall is.
fn walls_edit(ui: &mut Ui, s: &mut StageObject, feet: bool) {
    for side in CardinalSide::WALLS {
        let cur = s.slot(side);
        let mut slot = cur;
        let len = s.len(side);
        ui.push_id(("wall", side as u8), |ui| {
            egui::ComboBox::from_label(side.label()).selected_text(cur.label()).width(150.0).show_ui(ui, |ui| {
                for k in s.wall_choices(side) {
                    if ui.selectable_label(k.same_kind(cur), k.label()).clicked() {
                        slot = k;
                    }
                }
            });
            match &mut slot {
                WallSlot::HingedFlats { panel_count, hinge_edge, max_swing_deg, width_m, height_m } => {
                    ui.add(egui::Slider::new(panel_count, 1..=8).text("panels"));
                    ui.horizontal(|ui| {
                        ui.label("Hinged on");
                        for (k, n) in [(HingeEdge::Left, "left"), (HingeEdge::Right, "right"), (HingeEdge::Both, "both ends")] {
                            ui.selectable_value(hinge_edge, k, n);
                        }
                    });
                    ui.add(egui::Slider::new(max_swing_deg, 10.0..=180.0).suffix("°").fixed_decimals(0).text("opens up to"));
                    let mut w = width_m.unwrap_or(len);
                    if len_edit(ui, "Width", &mut w, feet, 0.2, len) {
                        *width_m = Some(w);
                    }
                    let mut h = height_m.unwrap_or(s.dimensions.height_m);
                    if len_edit(ui, "Height", &mut h, feet, 0.2, s.dimensions.height_m) {
                        *height_m = Some(h);
                    }
                }
                WallSlot::ArchOpening { width_m, height_m } => {
                    len_edit(ui, "Width", width_m, feet, 0.2, len);
                    len_edit(ui, "Height", height_m, feet, 0.2, s.dimensions.height_m);
                }
                _ => {}
            }
        });
        if slot != cur {
            s.swap_wall(side, slot);
        }
    }
}

/// The finish of the whole body, and of sides that differ.
fn faces_edit(ui: &mut Ui, s: &mut StageObject) {
    let usual = SurfaceStyle::new(Material::PaintedWood, [206, 194, 166]);
    let mut all = s.surfaces.default.clone().unwrap_or(usual);
    let was = all.clone();
    surface_edit(ui, "All walls", &mut all);
    if all != was {
        s.surfaces.default = Some(all.clone());
    }
    for side in CardinalSide::WALLS.into_iter().chain([CardinalSide::Top]) {
        let mut own = s.surfaces.side(side).cloned();
        let mut on = own.is_some();
        if ui.checkbox(&mut on, format!("{} is different", side.label())).changed() {
            own = on.then(|| all.clone());
            s.surfaces.set_side(side, own.clone());
        }
        if let Some(mut f) = own {
            let was = f.clone();
            surface_edit(ui, side.label(), &mut f);
            if f != was {
                s.surfaces.set_side(side, Some(f));
            }
        }
    }
}

impl App {
    /// A roof for any set piece.
    pub fn piece_roof_section(&mut self, ui: &mut Ui, idx: usize) {
        let feet = self.feet;
        let Some(p) = self.state_mut().pieces.get_mut(idx).filter(|p| p.structure.is_none()) else { return };
        egui::CollapsingHeader::new("Roof").id_salt("any_roof").show(ui, |ui| {
            let mut on = p.roof.is_some();
            if ui.checkbox(&mut on, "Put a roof on it").changed() {
                p.roof = on.then(|| StageObject::of_piece(p).roof);
            }
            let hints = p.roof.is_some().then(|| StageObject::of_piece(p).suggest_roofs());
            if let Some(r) = &mut p.roof {
                r.suggested_styles = hints.unwrap_or_default();
                roof_edit(ui, r, feet);
            }
        });
    }
}

fn wheels_edit(ui: &mut Ui, s: &mut StageObject, feet: bool, stage: (f32, f32)) {
    let mut on = s.caster_base.as_ref().map(|c| c.enabled).unwrap_or(false);
    if ui.checkbox(&mut on, "On wheels").changed() {
        s.caster_base.get_or_insert(CasterBase { enabled: on, wheel_count: 4, wheel_radius_m: 0.06, brakes_locked: false, travel_bounds: None }).enabled = on;
    }
    let Some(c) = s.caster_base.as_mut().filter(|c| c.enabled) else { return };
    let txt = if c.brakes_locked { "🔒 Brakes ON (click to release)" } else { "Brakes off (click to lock)" };
    if ui.selectable_label(c.brakes_locked, txt).on_hover_text("With the brakes on it can't be dragged").clicked() {
        c.brakes_locked = !c.brakes_locked;
    }
    ui.add(egui::Slider::new(&mut c.wheel_count, 3..=12).text("wheels"));
    len_edit(ui, "Wheel radius", &mut c.wheel_radius_m, feet, 0.02, 0.3);
    let mut track = c.travel_bounds.is_some();
    if ui.checkbox(&mut track, "Keep inside a floor area").changed() {
        c.travel_bounds = track.then_some(FloorBounds { min_x_m: -stage.0, max_x_m: stage.0, min_z_m: -stage.1, max_z_m: 0.0 });
    }
    if let Some(b) = &mut c.travel_bounds {
        len_edit(ui, "Furthest stage right", &mut b.min_x_m, feet, -30.0, 30.0);
        len_edit(ui, "Furthest stage left", &mut b.max_x_m, feet, -30.0, 30.0);
        let (mut up, mut down) = (-b.min_z_m, -b.max_z_m);
        len_edit(ui, "Furthest upstage", &mut up, feet, -10.0, 40.0);
        len_edit(ui, "Furthest downstage", &mut down, feet, -10.0, 40.0);
        (b.min_z_m, b.max_z_m) = (-up, -down);
    }
}

fn side_pick(ui: &mut Ui, side: &mut CardinalSide) {
    ui.horizontal(|ui| {
        ui.label("On the");
        for k in CardinalSide::WALLS {
            ui.selectable_value(side, k, k.label());
        }
    });
}

fn porch_edit(ui: &mut Ui, s: &mut StageObject, feet: bool) {
    let mut on = s.porch.is_some();
    if ui.checkbox(&mut on, "Has a porch").changed() {
        s.porch = on.then_some(PorchSpec { side: CardinalSide::Front, depth_m: 0.8, width_m: None, column_count: 2, step_height_m: 0.15, include_in_roof_span: true, roof: None });
    }
    let Some(p) = &mut s.porch else { return };
    side_pick(ui, &mut p.side);
    len_edit(ui, "Depth", &mut p.depth_m, feet, 0.2, 5.0);
    let mut own = p.width_m.is_some();
    if ui.checkbox(&mut own, "Its own width").changed() {
        p.width_m = own.then_some(s.dimensions.width_m);
    }
    if let Some(w) = &mut p.width_m {
        len_edit(ui, "Width", w, feet, 0.3, 15.0);
    }
    ui.add(egui::Slider::new(&mut p.column_count, 0..=10).text("columns"));
    len_edit(ui, "Step up", &mut p.step_height_m, feet, 0.0, 3.0);
    ui.checkbox(&mut p.include_in_roof_span, "The main roof covers it");
    if !p.include_in_roof_span {
        let mut own = p.roof.is_some();
        if ui.checkbox(&mut own, "A fancy roof of its own").changed() {
            p.roof = own.then(|| s.roof.clone());
        }
        if let Some(r) = &mut p.roof {
            ui.push_id("porch_roof", |ui| roof_edit(ui, r, feet));
        }
    }
}

fn parts_edit(ui: &mut Ui, s: &mut StageObject, feet: bool, lights: &[(String, u32)]) {
    ui.horizontal_wrapped(|ui| {
        for (k, name) in NewPart::ALL {
            if ui.small_button(format!("+ {name}")).clicked() {
                s.add(k, CardinalSide::Front);
            }
        }
    });
    let mut gone = None;
    for (i, p) in s.parts.iter_mut().enumerate() {
        egui::CollapsingHeader::new(p.label.as_str()).id_salt(("st_part", i)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut p.label);
            });
            if let Some(side) = &mut p.side {
                side_pick(ui, side);
            }
            let whole = matches!(p.kind, ScenicPartKind::WallFlat { is_hinged_flat: true });
            if !whole {
                len_edit(ui, "Width", &mut p.dimensions.width_m, feet, 0.02, 15.0);
                len_edit(ui, "Height", &mut p.dimensions.height_m, feet, 0.02, 10.0);
                len_edit(ui, "Along", &mut p.local_offset_m.x, feet, -8.0, 8.0);
                len_edit(ui, "Up", &mut p.local_offset_m.y, feet, 0.0, 10.0);
            }
            match &mut p.kind {
                ScenicPartKind::Door { swing_inward, has_handle } => {
                    ui.checkbox(swing_inward, "Opens inwards");
                    ui.checkbox(has_handle, "Has a handle");
                }
                ScenicPartKind::Drawer { .. } => {
                    len_edit(ui, "Drawer depth", &mut p.dimensions.depth_m, feet, 0.05, 3.0);
                }
                ScenicPartKind::Column { profile } => {
                    ui.horizontal(|ui| {
                        for (k, n) in ColumnStyle::ALL {
                            ui.selectable_value(profile, k, n);
                        }
                    });
                    len_edit(ui, "Outwards", &mut p.local_offset_m.z, feet, -8.0, 8.0);
                }
                ScenicPartKind::PracticalLight { lighting_patch_id, gel_code, intensity_pct, .. } => {
                    len_edit(ui, "Outwards", &mut p.local_offset_m.z, feet, -8.0, 8.0);
                    let cur = lighting_patch_id.clone().unwrap_or_else(|| "its own switch".into());
                    egui::ComboBox::from_label("Follows").selected_text(cur).show_ui(ui, |ui| {
                        ui.selectable_value(lighting_patch_id, None, "its own switch");
                        for (n, _) in lights {
                            ui.selectable_value(lighting_patch_id, Some(n.clone()), n.as_str());
                        }
                    });
                    if lighting_patch_id.is_none() {
                        ui.add(egui::Slider::new(intensity_pct, 0.0..=100.0).suffix("%").fixed_decimals(0).text("bright"));
                    }
                    let cur = gel_code.clone().unwrap_or_else(|| "Warm white".into());
                    egui::ComboBox::from_label("Colour").selected_text(cur).show_ui(ui, |ui| {
                        ui.selectable_value(gel_code, None, "Warm white");
                        for (n, _) in GEL_LIBRARY.iter().filter(|g| g.0.starts_with('L')) {
                            let code = n.split(' ').next().unwrap_or(n).to_string();
                            ui.selectable_value(gel_code, Some(code), *n);
                        }
                    });
                }
                _ => {}
            }
            surface_edit(ui, "Colour", &mut p.surface);
            if ui.small_button("🗑 Remove").clicked() {
                gone = Some(p.id.clone());
            }
        });
    }
    if let Some(id) = gone {
        s.remove_part(&id);
    }
}
