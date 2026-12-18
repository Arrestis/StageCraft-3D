// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Controls for the expandable venue and equipment manager: My venues, the rigging you add,
//! the fixture library (with DMX, gel, gobo and focus), and the DMX patch tab.

use crate::app::*;
use crate::model::*;
use crate::panels::{heading, len_edit, ACCENT};
use crate::rig::OBJ_RIG;
use crate::scene::*;
use crate::venue_lib::{self, VenueFile};
use egui::{Color32, RichText, Ui};

/// A place a new fixture can hang.
#[derive(Clone)]
pub enum Hang {
    Batten(usize),
    Rig(u32),
    Floor,
    Foh,
    /// On the floor at the foot of the cyc.
    Groundrow,
    /// On a new boom, ladder or stand.
    New(RigKind),
}

impl App {
    /// Haze in the air: the strongest running hazer in this scene (cue lighting only).
    pub fn haze_level(&self) -> f32 {
        if self.work_mode {
            return 0.0;
        }
        match &self.show_rt.lights {
            Some(now) => self.state().lights.iter().zip(now).filter(|(l, _)| l.kind.makes_fog()).map(|(_, n)| n.0).fold(0.0, f32::max),
            None => self.state().lights.iter().filter(|l| l.kind.makes_fog()).map(|l| l.intensity).fold(0.0, f32::max),
        }
    }

    fn take_id(&mut self) -> u32 {
        let id = self.project.next_id.max(1);
        self.project.next_id = id + 1;
        id
    }

    pub fn add_rig(&mut self, kind: RigKind) -> usize {
        let id = self.take_id();
        let item = crate::rig::new_item(kind, &self.project.venue, id, &self.project.rig);
        self.project.rig.push(item);
        let idx = self.project.rig.len() - 1;
        self.sel = OBJ_RIG + idx as u32;
        self.show_rigging = true;
        idx
    }

    /// Move a rig item across the floor plan; a winch and the bar it carries move together.
    pub fn move_rig(&mut self, idx: usize, x: f32, z: f32) {
        let Some(r) = self.project.rig.get(idx) else { return };
        let (dx, dz) = (x - r.pos[0], z - r.pos[2]);
        let id = r.id;
        let partner = if r.kind == RigKind::Winch {
            r.carries.and_then(|c| self.project.rig.iter().position(|q| q.id == c))
        } else {
            crate::rig::carried_by(&self.project.rig, id)
        };
        for i in [Some(idx), partner].into_iter().flatten() {
            let q = &mut self.project.rig[i];
            q.pos[0] += dx;
            q.pos[2] += dz;
        }
    }

    pub fn duplicate_rig(&mut self, idx: usize) {
        let Some(mut r) = self.project.rig.get(idx).cloned() else { return };
        let old = r.id;
        r.id = self.take_id();
        r.name = format!("{} copy", r.name);
        r.carries = None;
        if r.kind.is_bar() || r.kind == RigKind::MaskingBorder {
            r.pos[2] -= 1.0;
        } else {
            r.pos[0] += 1.0;
        }
        let new = r.id;
        self.project.rig.push(r);
        // The fixtures on it come too.
        for sc in self.project.scenes.iter_mut() {
            let copies: Vec<Light> = sc
                .state
                .lights
                .iter()
                .filter(|l| matches!(l.mount, LightMount::Rig { id, .. } if id == old))
                .map(|l| {
                    let mut c = l.clone();
                    if let LightMount::Rig { along, .. } = c.mount {
                        c.mount = LightMount::Rig { id: new, along };
                    }
                    c.name = format!("{} copy", c.name);
                    c.dmx = Dmx::default();
                    c
                })
                .collect();
            sc.state.lights.extend(copies);
            crate::patch::auto_patch(&mut sc.state.lights);
        }
        self.sel = OBJ_RIG + (self.project.rig.len() - 1) as u32;
    }

    /// Remove a rig item and the fixtures on it (from every scene).
    pub fn remove_rig(&mut self, idx: usize) {
        if idx >= self.project.rig.len() {
            return;
        }
        let id = self.project.rig.remove(idx).id;
        for r in self.project.rig.iter_mut() {
            if r.carries == Some(id) {
                r.carries = None;
            }
        }
        for sc in self.project.scenes.iter_mut() {
            sc.state.lights.retain(|l| !matches!(l.mount, LightMount::Rig { id: m, .. } if m == id));
        }
    }

    /// Remove a fixture from this scene, and the same fixture from the other scenes.
    pub fn remove_light(&mut self, idx: usize) {
        let cur = self.project.current;
        let Some(l) = self.state().lights.get(idx).cloned() else { return };
        for (si, sc) in self.project.scenes.iter_mut().enumerate() {
            if si == cur {
                sc.state.lights.remove(idx);
            } else if sc.state.lights.get(idx).map(|o| o.name == l.name && o.kind == l.kind).unwrap_or(false) {
                sc.state.lights.remove(idx);
            }
        }
    }

    /// Copy the fixed facts of the current scene's fixtures (name, type, patch, gel, gobo,
    /// focus, mount) to the same fixtures in the other scenes; levels and colours stay per scene.
    pub fn sync_rig_facts(&mut self) {
        let cur = self.project.current;
        let src = self.state().lights.clone();
        for (si, sc) in self.project.scenes.iter_mut().enumerate() {
            if si == cur {
                continue;
            }
            for (i, l) in sc.state.lights.iter_mut().enumerate() {
                if let Some(s) = src.get(i) {
                    if s.kind == l.kind || s.name == l.name {
                        l.name = s.name.clone();
                        l.kind = s.kind;
                        l.dmx = s.dmx;
                        l.gel = s.gel.clone();
                        l.gobo = s.gobo;
                        l.focus = s.focus.clone();
                        l.mount = s.mount.clone();
                        l.beam_deg = s.beam_deg;
                        (l.edge, l.iris, l.track, l.fx, l.prism, l.stack, l.piece) = (s.edge, s.iris, s.track, s.fx, s.prism, s.stack, s.piece);
                    }
                }
            }
        }
    }

    /// Add a fixture to every scene, hung in the given place, and select it.
    pub fn add_fixture(&mut self, kind: LightKind, hang: Hang) {
        let n = self.state().lights.iter().filter(|l| l.kind == kind).count() + 1;
        let mut l = Light { name: format!("{} {n}", kind.short()), kind, beam_deg: kind.default_beam(), ..Default::default() };
        if !kind.is_lantern() {
            l.intensity = if kind.makes_fog() { 0.0 } else { 0.8 };
        }
        if kind == LightKind::LineArray {
            l.stack = 6;
        }
        self.hang_fixture(l, hang);
    }

    /// Hang a new light (from the library or of a plain kind) somewhere, in every scene.
    pub fn hang_fixture(&mut self, mut l: Light, hang: Hang) {
        let v = self.project.venue.clone();
        let kind = l.kind;
        let n = self.state().lights.iter().filter(|q| q.kind == kind).count() + 1;
        let d = v.stage_depth;
        let hang = match hang {
            Hang::New(k) => {
                let i = self.add_rig(k);
                Hang::Rig(self.project.rig[i].id)
            }
            h => h,
        };
        match hang {
            Hang::New(_) => {}
            Hang::Groundrow => {
                let on = self.state().lights.iter().filter(|q| matches!(&q.mount, LightMount::Fixed { position_name, .. } if position_name.contains("Groundrow"))).count();
                let x = [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0][on % 7] * (v.pros_width / 7.0);
                l.mount = LightMount::Fixed { pos: [x, 0.15, -(d - 1.3).max(0.5)], position_name: "Groundrow (floor)".into() };
                l.target = [x, v.pros_height * 0.45, -(d - 0.3)];
            }
            Hang::Batten(i) => {
                let dist = self.state().battens.get(i).map(|b| b.dist).unwrap_or(2.0);
                let x = self.state().lights.iter().filter(|q| matches!(q.mount, LightMount::Batten { index, .. } if index == i)).count() as f32 * 0.5 - 1.0;
                l.mount = LightMount::Batten { index: i, x };
                l.target = [x, 0.0, -dist + 0.5];
            }
            Hang::Rig(id) => {
                let r = self.project.rig.iter().find(|r| r.id == id).cloned();
                let on = self.state().lights.iter().filter(|q| matches!(q.mount, LightMount::Rig { id: m, .. } if m == id)).count() as f32;
                let along = match &r {
                    Some(r) if r.kind.is_upright() => (r.length - 0.2 - on * 0.5).max(0.4),
                    Some(r) => (-r.length * 0.5 + 0.4 + on * 0.6).min(r.length * 0.5),
                    None => 0.0,
                };
                l.mount = LightMount::Rig { id, along };
                let p = crate::rig::mount_point(&self.project.rig, id, along).map(|p| p.arr()).unwrap_or([0.0, 5.0, 0.0]);
                l.target = if r.as_ref().map(|r| r.kind.is_upright()).unwrap_or(false) { [0.0, 1.2, p[2]] } else { [p[0], 0.0, p[2].min(0.0) + if p[2] > 0.0 { -2.0 } else { 0.5 }] };
            }
            Hang::Floor => {
                let x = if n % 2 == 0 { -1.5 } else { 1.5 };
                l.mount = LightMount::Fixed { pos: [x * (v.pros_width * 0.3), 0.3, -d * 0.8], position_name: "Floor stand".into() };
                l.target = [0.0, 1.0, -d * 0.3];
                let side = x.signum() * (v.pros_width * 0.5 + 0.6);
                let place = match kind {
                    LightKind::Hazer | LightKind::Fogger => Some(([side * 0.85, 0.0, -d * 0.6], [0.0, 1.0, -d * 0.3], "Wings")),
                    LightKind::LineArray => Some(([side, v.pros_height + 0.3, 0.5], [x, 0.0, v.house_start_z() + 6.0], "Hung by the arch")),
                    LightKind::Monitor => Some(([x, 0.0, -0.4], [x * 0.8, 1.2, -d * 0.6], "Stage edge")),
                    LightKind::Microphone | LightKind::MicBoom => Some(([x * 0.4, 0.0, -0.9], [x * 0.4, 1.4, -3.0], "On the stage")),
                    // Effects and pyro stand on the stage floor, firing up (lasers aim upstage).
                    LightKind::Laser => Some(([x * 0.3, 0.3, -d * 0.85], [0.0, 2.5, -0.5], "On the stage")),
                    k if k.is_effect() => Some(([x * (v.pros_width * 0.25), 0.0, -d * 0.35 - (n as f32 % 3.0) * 0.4], [x * (v.pros_width * 0.25), 6.0, -d * 0.5], "On the stage")),
                    k if !k.is_lantern() => Some(([side, 0.35, 0.4], [x * 2.0, 1.2, v.house_start_z() + 6.0], "Beside the arch")),
                    _ => None,
                };
                if let Some((pos, target, name)) = place {
                    l.mount = LightMount::Fixed { pos, position_name: name.into() };
                    l.target = target;
                }
            }
            Hang::Foh => {
                let z = v.house_start_z() + 3.5;
                l.mount = LightMount::Fixed { pos: [0.0, v.pros_height + 1.0, z], position_name: "FOH bar".into() };
                l.target = [0.0, 1.2, -1.0];
            }
        }
        for sc in self.project.scenes.iter_mut() {
            sc.state.lights.push(l.clone());
            crate::patch::auto_patch(&mut sc.state.lights);
        }
        self.sel = OBJ_LIGHT + (self.state().lights.len() - 1) as u32;
        self.show_beams = true;
    }

    /// Everything a fixture can hang on, for menus.
    pub fn hang_places(&self) -> Vec<(String, Hang)> {
        let mut out = Vec::new();
        for r in &self.project.rig {
            if r.kind.holds_fixtures() {
                out.push((format!("{} {}", r.kind.icon(), r.name), Hang::Rig(r.id)));
            }
        }
        for (i, b) in self.state().battens.iter().enumerate() {
            if matches!(b.kind, BattenKind::Lighting | BattenKind::Scenery) {
                out.push((format!("⬆ {} (fly bar)", b.name), Hang::Batten(i)));
            }
        }
        out.push(("┃ Lighting boom (a new one)".into(), Hang::New(RigKind::SideBoom)));
        out.push(("▥ Lighting ladder (a new one)".into(), Hang::New(RigKind::Ladder)));
        out.push(("⅄ Floor stand".into(), Hang::Floor));
        out.push(("▬ Groundrow (floor, by the cyc)".into(), Hang::Groundrow));
        out.push(("🏛 FOH (over the audience)".into(), Hang::Foh));
        out
    }

    /// A test rig for pictures: a truss on a winch, booms, a tower, movers, LED wash, hazer, gobo.
    pub fn demo_rig(&mut self) {
        let t = self.add_rig(RigKind::Truss);
        let w = self.add_rig(RigKind::Winch);
        let tid = self.project.rig[t].id;
        self.project.rig[t].pos = [0.0, 4.5, -2.6];
        self.project.rig[t].length = 5.0;
        let wy = self.project.venue.tower_height() - 0.3;
        self.project.rig[w].pos = [0.0, wy, -2.6];
        self.project.rig[w].drop = (wy - 0.45 - 4.5).max(0.2);
        self.project.rig[w].carries = Some(tid);
        let b = self.add_rig(RigKind::SideBoom);
        let tw = self.add_rig(RigKind::TrussTower);
        let leg = self.add_rig(RigKind::MaskingLeg);
        let _ = leg;
        crate::rig::apply(&mut self.project.rig);
        let bid = self.project.rig[b].id;
        let twid = self.project.rig[tw].id;
        self.add_fixture(LightKind::MovingSpot, Hang::Rig(tid));
        self.add_fixture(LightKind::MovingSpot, Hang::Rig(tid));
        self.add_fixture(LightKind::LedWash, Hang::Rig(tid));
        self.add_fixture(LightKind::MovingBeam, Hang::Rig(twid));
        self.add_fixture(LightKind::Profile, Hang::Rig(bid));
        self.add_fixture(LightKind::Hazer, Hang::Floor);
        self.add_fixture(LightKind::Speaker, Hang::Floor);
        let n = self.state().lights.len();
        let s = self.state_mut();
        s.lights[n - 7].gobo = 1;
        s.lights[n - 7].color = [0.4, 0.9, 0.5];
        s.lights[n - 7].target = [-2.6, 0.0, -4.2];
        s.lights[n - 7].beam_deg = 34.0;
        s.lights[n - 6].color = [1.0, 0.3, 0.7];
        s.lights[n - 6].target = [1.4, 0.0, -1.5];
        s.lights[n - 5].color = [0.3, 0.45, 1.0];
        s.lights[n - 4].color = [1.0, 1.0, 1.0];
        s.lights[n - 2].intensity = 0.6;
        self.sel = OBJ_RIG + t as u32;
    }

    // ------------------------------------------------------------------ Lights tab: rig + fixtures

    pub fn rig_section(&mut self, ui: &mut Ui) {
        heading(ui, "Add rigging");
        ui.label(RichText::new("Bars, booms, stands, truss, winches and masking – drag them in the view (Shift-drag = trim), arrows nudge, Q/E turn.").size(11.5).color(Color32::from_gray(160)));
        let mut add = None;
        egui::Grid::new("rig_add").num_columns(3).spacing([4.0, 4.0]).show(ui, |ui| {
            for (i, k) in RigKind::ALL.iter().enumerate() {
                if ui.button(format!("{} {}", k.icon(), k.label().split(" (").next().unwrap_or(""))).on_hover_text(k.label()).clicked() {
                    add = Some(*k);
                }
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
        if let Some(k) = add {
            self.add_rig(k);
        }
        if !self.project.rig.is_empty() {
            ui.add_space(4.0);
            let sel = self.sel;
            let feet = self.feet;
            let mut pick = None;
            for (i, r) in self.project.rig.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut r.visible, "");
                    let what = match r.kind {
                        k if k.is_upright() => fmt_len(r.length, feet),
                        RigKind::MaskingLeg => format!("{} high", fmt_len(r.drop, feet)),
                        RigKind::Winch => format!("cable {}", fmt_len(r.drop, feet)),
                        _ => format!("trim {}", fmt_len(r.pos[1], feet)),
                    };
                    let txt = format!("{} {} · {what}", r.kind.icon(), r.name);
                    if ui.selectable_label(sel == OBJ_RIG + i as u32, txt).clicked() {
                        pick = Some(i);
                    }
                });
            }
            if let Some(i) = pick {
                self.sel = OBJ_RIG + i as u32;
            }
        }
    }

    pub fn fixture_section(&mut self, ui: &mut Ui) {
        heading(ui, "Add a fixture");
        let places = self.hang_places();
        let mut add: Option<(LightKind, Hang)> = None;
        ui.horizontal_wrapped(|ui| {
            for k in LightKind::ALL {
                ui.menu_button(format!("+ {}", k.short()), |ui| {
                    ui.label(RichText::new(format!("{} – hang it on:", k.label())).strong());
                    let fp = k.footprint();
                    ui.label(RichText::new(if fp > 0 { format!("{fp} DMX channel{}", if fp == 1 { "" } else { "s" }) } else { "Not on DMX".into() }).size(11.0).color(Color32::from_gray(150)));
                    ui.separator();
                    for (n, h) in &places {
                        if ui.button(n).clicked() {
                            add = Some((k, h.clone()));
                            ui.close();
                        }
                    }
                });
            }
        });
        if let Some((k, h)) = add {
            self.add_fixture(k, h);
        }
    }

    // ------------------------------------------------------------------ inspectors

    pub fn rig_inspector(&mut self, ui: &mut Ui, idx: usize, now: f64) {
        let feet = self.feet;
        let others: Vec<(u32, String)> = self.project.rig.iter().filter(|r| r.kind.is_bar()).map(|r| (r.id, r.name.clone())).collect();
        let id = self.project.rig[idx].id;
        let carried_by = crate::rig::carried_by(&self.project.rig, id).map(|w| self.project.rig[w].name.clone());
        let n_fix = self.state().lights.iter().filter(|l| matches!(l.mount, LightMount::Rig { id: m, .. } if m == id)).count();
        let (mut dup, mut del, mut add_fix) = (false, false, None);
        let max_trim = self.project.venue.max_trim().max(self.project.venue.tower_height());
        {
            let r = &mut self.project.rig[idx];
            heading(ui, &format!("{} {}", r.kind.icon(), r.kind.label()));
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut r.name);
            });
            ui.label(RichText::new("Position").strong());
            len_edit(ui, "Across (+ = stage left)", &mut r.pos[0], feet, -40.0, 40.0);
            let mut up = -r.pos[2];
            if len_edit(ui, "Upstage of setting line", &mut up, feet, -40.0, 40.0) {
                r.pos[2] = -up;
            }
            match r.kind {
                k if k.is_bar() || k == RigKind::MaskingBorder => {
                    if let Some(w) = &carried_by {
                        ui.label(RichText::new(format!("Trim {} – set by {w}", fmt_len(r.pos[1], feet))).color(ACCENT));
                    } else {
                        len_edit(ui, "Trim height", &mut r.pos[1], feet, 0.3, max_trim);
                    }
                }
                RigKind::Winch => {
                    len_edit(ui, "Motor height", &mut r.pos[1], feet, 0.5, 40.0);
                }
                _ => {
                    len_edit(ui, "Base height", &mut r.pos[1], feet, -3.0, 10.0);
                }
            }
            ui.horizontal(|ui| {
                ui.label("Turn");
                ui.add(egui::DragValue::new(&mut r.rot).speed(1.0).range(-180.0..=180.0).suffix("°"));
                for d in [-90.0f32, -15.0, 15.0, 90.0] {
                    if ui.small_button(format!("{d:+}°")).clicked() {
                        r.rot = deg_wrap(r.rot + d);
                    }
                }
            });
            ui.label(RichText::new("Size").strong());
            match r.kind {
                k if k.is_bar() => {
                    len_edit(ui, "Length", &mut r.length, feet, 0.5, 30.0);
                }
                k if k.is_upright() => {
                    len_edit(ui, "Height", &mut r.length, feet, 0.5, 12.0);
                }
                RigKind::Winch => {
                    len_edit(ui, "Cable let out", &mut r.drop, feet, 0.0, 40.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Carries");
                        let cur = r.carries.and_then(|c| others.iter().find(|(i, _)| *i == c)).map(|(_, n)| n.clone()).unwrap_or("nothing".into());
                        egui::ComboBox::from_id_salt("winch_carries").selected_text(cur).show_ui(ui, |ui| {
                            ui.selectable_value(&mut r.carries, None, "nothing");
                            for (i, n) in &others {
                                ui.selectable_value(&mut r.carries, Some(*i), n);
                            }
                        });
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Run:");
                        for (l, d) in [("⏫ Up 1 m", -1.0f32), ("⬆ 0.1", -0.1), ("⬇ 0.1", 0.1), ("⏬ Down 1 m", 1.0)] {
                            if ui.small_button(l).clicked() {
                                r.drop = (r.drop + d).clamp(0.0, 40.0);
                            }
                        }
                    });
                    ui.label(RichText::new("A carried bar or truss hangs from the hook: run the winch to fly it in or out.").size(11.0).color(Color32::from_gray(150)));
                }
                _ => {
                    len_edit(ui, "Width", &mut r.length, feet, 0.3, 30.0);
                    len_edit(ui, if r.kind == RigKind::MaskingLeg { "Height" } else { "Drop" }, &mut r.drop, feet, 0.2, 15.0);
                    crate::panels::color_edit(ui, "Colour", &mut r.color);
                }
            }
            if r.kind.holds_fixtures() {
                ui.separator();
                ui.label(format!("{n_fix} fixture{} on it", if n_fix == 1 { "" } else { "s" }));
                ui.horizontal_wrapped(|ui| {
                    for k in [LightKind::Profile, LightKind::Fresnel, LightKind::Par, LightKind::LedWash, LightKind::MovingSpot, LightKind::MovingBeam, LightKind::Pc, LightKind::SpeakerSmall, LightKind::Speaker, LightKind::SpeakerLarge] {
                        if ui.small_button(format!("+ {}", k.short())).clicked() {
                            add_fix = Some(k);
                        }
                    }
                });
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.checkbox(&mut r.visible, "Visible");
                if ui.button("⧉ Duplicate").clicked() {
                    dup = true;
                }
                if ui.button("🗑 Delete").clicked() {
                    del = true;
                }
            });
        }
        if let Some(k) = add_fix {
            self.add_fixture(k, Hang::Rig(id));
            self.notify(format!("{} clamped on – it's selected now", k.short()), now);
        }
        if dup {
            self.duplicate_rig(idx);
        }
        if del {
            self.delete_selected();
        }
    }

    /// The DMX, gel, gobo, focus and hanging part of the light inspector.
    pub fn light_patch_section(&mut self, ui: &mut Ui, idx: usize) {
        let places = self.hang_places();
        let feet = self.feet;
        let (foh_y, foh_z) = (self.project.venue.pros_height + 1.0, self.project.venue.house_start_z() + 3.5);
        let clash = crate::patch::clashes(&self.state().lights).contains(&idx);
        let rig = self.project.rig.clone();
        let battens = self.state().battens.clone();
        let mut rehang: Option<Hang> = None;
        let mut said: Option<String> = None;
        let mut changed = false;
        {
            let l = &mut self.state_mut().lights[idx];
            let fp = l.kind.footprint();
            ui.separator();
            ui.label(RichText::new("Patch").strong());
            if fp == 0 {
                ui.label(RichText::new("Not on DMX").color(Color32::from_gray(150)));
            } else {
                egui::Grid::new("dmx_grid").num_columns(2).show(ui, |ui| {
                    ui.label("Channel");
                    changed |= ui.add(egui::DragValue::new(&mut l.dmx.channel).range(0..=9999)).changed();
                    ui.end_row();
                    ui.label("Universe");
                    changed |= ui.add(egui::DragValue::new(&mut l.dmx.universe).range(1..=32767)).changed();
                    ui.end_row();
                    ui.label("Address");
                    changed |= ui.add(egui::DragValue::new(&mut l.dmx.address).range(0..=512)).changed();
                    ui.end_row();
                });
                let end = l.dmx.address as u32 + fp as u32 - 1;
                let txt = format!("Uses {fp} channel{} ({}/{}–{})", if fp == 1 { "" } else { "s" }, l.dmx.universe, l.dmx.address, end);
                ui.label(RichText::new(txt).size(11.0).color(if clash { Color32::from_rgb(255, 120, 100) } else { Color32::from_gray(150) }));
                if clash {
                    ui.label(RichText::new("⚠ Overlaps another fixture's addresses").color(Color32::from_rgb(255, 120, 100)));
                }
            }
            if l.kind.emits_light() {
                ui.horizontal(|ui| {
                    ui.label(if l.kind.mixes_colour() { "Colour preset" } else { "Gel" });
                    let shown = if l.gel.is_empty() { "Custom colour".to_string() } else { l.gel.clone() };
                    egui::ComboBox::from_id_salt("gel_pick").width(170.0).selected_text(shown).show_ui(ui, |ui| {
                        for (n, c) in GEL_LIBRARY {
                            let col = Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
                            if ui.selectable_label(l.gel == n, RichText::new(format!("● {n}")).color(col)).clicked() {
                                l.gel = if n.starts_with("Open") { String::new() } else { n.to_string() };
                                l.color = c;
                                changed = true;
                            }
                        }
                    });
                });
                ui.horizontal(|ui| {
                    let id = ui.scope_id().with(("gel_typed", idx));
                    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
                    let e = ui.add(egui::TextEdit::singleline(&mut t).hint_text("type it: L201, R80, congo").desired_width(150.0));
                    let go = ui.small_button("Use").clicked() || (e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if go {
                        match crate::lightplot::find_gel(&t) {
                            Some((name, Some(c))) => (l.gel, l.color, changed) = (name, c, true),
                            Some((name, None)) => {
                                said = Some(format!("{name} is noted on the plot. Its colour isn't in the list, so pick one that looks right."));
                                (l.gel, changed) = (name, true);
                            }
                            None => said = Some(format!("There's no gel called “{t}” in the list")),
                        }
                        t.clear();
                    }
                    ui.data_mut(|d| d.insert_temp(id, t));
                });
                if l.kind.takes_gobo() {
                    ui.horizontal(|ui| {
                        ui.label("Gobo");
                        egui::ComboBox::from_id_salt("gobo_pick").selected_text(GOBOS[(l.gobo as usize).min(GOBOS.len() - 1)]).show_ui(ui, |ui| {
                            for (i, n) in GOBOS.iter().enumerate() {
                                changed |= ui.selectable_value(&mut l.gobo, i as u8, *n).changed();
                            }
                        });
                    });
                }
            }
            ui.horizontal(|ui| {
                ui.label("Focus");
                changed |= ui.add(egui::TextEdit::singleline(&mut l.focus).hint_text("e.g. DSC chair, cyc").desired_width(f32::INFINITY)).changed();
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Hung on: {}", crate::patch::position_name(l, &battens, &rig)));
                ui.menu_button("Re-hang ▸", |ui| {
                    for (n, h) in &places {
                        if ui.button(n).clicked() {
                            rehang = Some(h.clone());
                            ui.close();
                        }
                    }
                });
            });
            if let LightMount::Rig { id, along } = &mut l.mount {
                if let Some(r) = rig.iter().find(|r| r.id == *id) {
                    let (lo, hi, label) = if r.kind.is_upright() { (0.2, r.length, "Height on it") } else { (-r.length * 0.5, r.length * 0.5, "Position along it") };
                    changed |= len_edit(ui, label, along, feet, lo, hi);
                }
            }
        }
        if let Some(s) = said {
            let now = ui.input(|i| i.time);
            self.notify(s, now);
        }
        if let Some(h) = rehang {
            let h = match h {
                Hang::New(k) => {
                    let i = self.add_rig(k);
                    self.sel = OBJ_LIGHT + idx as u32;
                    Hang::Rig(self.project.rig[i].id)
                }
                h => h,
            };
            let rig = self.project.rig.clone();
            let depth = self.project.venue.stage_depth;
            let p = light_pos(&self.state().lights[idx], &self.state().battens, &self.project.rig, &self.disp).arr();
            let l = &mut self.state_mut().lights[idx];
            l.mount = match h {
                Hang::Batten(i) => LightMount::Batten { index: i, x: p[0] },
                Hang::Rig(id) => {
                    let along = rig.iter().find(|r| r.id == id).map(|r| if r.kind.is_upright() { r.length - 0.2 } else { 0.0 }).unwrap_or(0.0);
                    LightMount::Rig { id, along }
                }
                Hang::Floor => LightMount::Fixed { pos: [p[0], 0.3, p[2].min(0.0)], position_name: "Floor stand".into() },
                Hang::Groundrow => LightMount::Fixed { pos: [p[0], 0.15, -(depth - 1.3).max(0.5)], position_name: "Groundrow (floor)".into() },
                Hang::New(_) => return,
                Hang::Foh => LightMount::Fixed { pos: [p[0], foh_y, foh_z], position_name: "FOH bar".into() },
            };
            changed = true;
        }
        if changed {
            self.sync_rig_facts();
        }
    }

    // ------------------------------------------------------------------ Patch tab

    pub fn patch_tab(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "DMX patch");
        let lights = &self.state().lights;
        let n_dmx = lights.iter().filter(|l| l.kind.footprint() > 0).count();
        let used: u32 = lights.iter().map(|l| l.kind.footprint() as u32).sum();
        let unis = {
            let mut u: Vec<u16> = lights.iter().filter(|l| l.kind.footprint() > 0 && l.dmx.address > 0).map(|l| l.dmx.universe).collect();
            u.sort_unstable();
            u.dedup();
            u
        };
        let clashes = crate::patch::clashes(lights);
        ui.label(format!("{n_dmx} fixtures · {used} DMX channels · universe{} {}", if unis.len() == 1 { "" } else { "s" }, unis.iter().map(|u| u.to_string()).collect::<Vec<_>>().join(", ")));
        if clashes.is_empty() {
            ui.label(RichText::new("✔ No address clashes").color(Color32::from_rgb(120, 200, 120)));
        } else {
            ui.label(RichText::new(format!("⚠ {} fixtures overlap another's addresses", clashes.len())).color(Color32::from_rgb(255, 120, 100)));
        }
        let (mut auto, mut renumber, mut export, mut import) = (false, false, false, false);
        ui.horizontal_wrapped(|ui| {
            auto = ui.button("🪄 Patch new fixtures").on_hover_text("Give unpatched fixtures the next free channel and address").clicked();
            renumber = ui.button("🔢 Re-patch everything").on_hover_text("Number every fixture again from channel 1, address 1/1").clicked();
        });
        ui.horizontal_wrapped(|ui| {
            export = ui.button("📤 Export patch (CSV)…").on_hover_text("For ETC Eos, ChamSys MagicQ, QLC+ or your paperwork").clicked();
            import = ui.button("📥 Import patch (CSV)…").on_hover_text("Read channels / addresses back from a console's CSV").clicked();
        });
        ui.separator();
        let sel = self.sel;
        let mut pick = None;
        let mut changed = false;
        let rig = self.project.rig.clone();
        let battens = self.state().battens.clone();
        egui::Grid::new("patch_grid").num_columns(5).striped(true).spacing([6.0, 3.0]).show(ui, |ui| {
            ui.label(RichText::new("Ch").strong());
            ui.label(RichText::new("Fixture").strong());
            ui.label(RichText::new("Univ").strong());
            ui.label(RichText::new("Addr").strong());
            ui.label(RichText::new("Hung on").strong());
            ui.end_row();
            for (i, l) in self.state_mut().lights.iter_mut().enumerate() {
                let fp = l.kind.footprint();
                changed |= ui.add(egui::DragValue::new(&mut l.dmx.channel).range(0..=9999)).changed();
                let mut t = RichText::new(format!("{} · {}", l.name, l.kind.short()));
                if clashes.contains(&i) {
                    t = t.color(Color32::from_rgb(255, 130, 110));
                }
                if ui.selectable_label(sel == OBJ_LIGHT + i as u32, t).on_hover_text(format!("{} channel(s){}", fp, if l.gel.is_empty() { String::new() } else { format!(" · {}", l.gel) })).clicked() {
                    pick = Some(i);
                }
                if fp > 0 {
                    changed |= ui.add(egui::DragValue::new(&mut l.dmx.universe).range(1..=32767)).changed();
                    changed |= ui.add(egui::DragValue::new(&mut l.dmx.address).range(0..=512)).changed();
                } else {
                    ui.label("–");
                    ui.label("–");
                }
                ui.label(RichText::new(crate::patch::position_name(l, &battens, &rig)).size(11.0).color(Color32::from_gray(160)));
                ui.end_row();
            }
        });
        if let Some(i) = pick {
            self.sel = OBJ_LIGHT + i as u32;
        }
        if auto {
            crate::patch::auto_patch(&mut self.state_mut().lights);
            changed = true;
            self.notify("New fixtures patched", now);
        }
        if renumber {
            crate::patch::repatch_all(&mut self.state_mut().lights);
            changed = true;
            self.notify("Every fixture re-patched from 1/1", now);
        }
        if changed {
            self.sync_rig_facts();
        }
        if export {
            self.export_patch_csv(now);
        }
        if import {
            self.import_patch_csv(now);
        }
    }

    fn export_patch_csv(&mut self, now: f64) {
        let name = format!("{} patch.csv", self.project.name.replace(['/', '\\', ':'], "-"));
        let Some(path) = rfd::FileDialog::new().add_filter("CSV patch", &["csv"]).set_file_name(name).save_file() else { return };
        let s = self.state();
        let pos: Vec<[f32; 3]> = s.lights.iter().map(|l| light_pos(l, &s.battens, &self.project.rig, &self.disp).arr()).collect();
        let csv = crate::patch::to_csv(&s.lights, &s.battens, &self.project.rig, &pos);
        match std::fs::write(&path, csv) {
            Ok(_) => self.notify("Patch exported", now),
            Err(e) => self.notify(format!("Couldn't save the patch: {e}"), now),
        }
    }

    fn import_patch_csv(&mut self, now: f64) {
        let Some(path) = rfd::FileDialog::new().add_filter("CSV patch", &["csv", "txt"]).pick_file() else { return };
        let res = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| crate::patch::apply_csv(&mut self.state_mut().lights, &t));
        match res {
            Ok(n) => {
                self.sync_rig_facts();
                self.notify(format!("Patch read: {n} fixture{} updated", if n == 1 { "" } else { "s" }), now);
            }
            Err(e) => self.notify(format!("Couldn't read that patch: {e}"), now),
        }
    }

    // ------------------------------------------------------------------ My venues

    /// Switch to a saved venue, with its own house rig if it was saved with one.
    pub fn set_venue_file(&mut self, vf: &VenueFile, now: f64) {
        self.project.rig.clear();
        self.set_venue(vf.venue.clone(), now);
        if vf.has_rig() {
            self.project.rig = vf.rig.clone();
            let max_id = self.project.rig.iter().map(|r| r.id).max().unwrap_or(0);
            self.project.next_id = self.project.next_id.max(max_id + 1);
            for sc in self.project.scenes.iter_mut() {
                if let Some(b) = &vf.battens {
                    sc.state.battens = b.clone();
                }
                if let Some(l) = &vf.lights {
                    sc.state.lights = l.clone();
                }
                for p in sc.state.pieces.iter_mut() {
                    p.flown_on = None;
                }
            }
            self.snap_display();
            self.notify(format!("Venue: {} – with its saved rig", vf.venue.name), now);
        }
    }

    fn current_as_file(&self, with_rig: bool) -> VenueFile {
        let mut vf = VenueFile::new(self.project.venue.clone());
        if with_rig {
            vf.rig = self.project.rig.clone();
            vf.battens = Some(self.state().battens.clone());
            vf.lights = Some(self.state().lights.clone());
        }
        vf
    }

    /// Keep a venue in My venues (on disk unless making test pictures).
    pub fn keep_venue(&mut self, vf: VenueFile, now: f64) {
        let key = vf.venue.key.clone();
        let msg = if self.test_mode {
            Ok(())
        } else {
            venue_lib::save(&vf).map(|_| ())
        };
        match msg {
            Ok(_) => self.notify(format!("Saved to My venues: {}", vf.venue.name), now),
            Err(e) => self.notify(format!("Couldn't save the venue: {e}"), now),
        }
        if let Some(i) = self.my_venues.iter().position(|v| v.venue.key == key) {
            self.my_venues[i] = vf;
        } else {
            self.my_venues.push(vf);
            self.my_venues.sort_by(|a, b| a.venue.name.to_lowercase().cmp(&b.venue.name.to_lowercase()));
        }
    }

    fn taken_keys(&self) -> Vec<String> {
        self.venues.iter().map(|v| v.key.clone()).chain(self.my_venues.iter().map(|v| v.venue.key.clone())).collect()
    }

    pub fn venue_library_section(&mut self, ui: &mut Ui, now: f64) {
        heading(ui, "My venues");
        if self.my_venues.is_empty() {
            ui.label(RichText::new("Theatres you add or save are kept on this computer and listed here.").size(11.5).color(Color32::from_gray(150)));
        }
        let cur = self.project.venue.key.clone();
        let mut pick = None;
        let mut export = None;
        let mut delete = None;
        for (i, vf) in self.my_venues.iter().enumerate() {
            ui.horizontal(|ui| {
                let sel = cur == vf.venue.key || cur == format!("{}_edited", vf.venue.key);
                let mut t = RichText::new(&vf.venue.name).strong();
                if vf.has_rig() {
                    t = RichText::new(format!("{} 💡", vf.venue.name)).strong();
                }
                if ui.selectable_label(sel, t).on_hover_text(if vf.has_rig() { "Saved with its own rig" } else { "Dimensions only" }).clicked() {
                    pick = Some(i);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").on_hover_text("Remove from My venues").clicked() {
                        delete = Some(i);
                    }
                    if ui.small_button("📤").on_hover_text("Export as .venue.json").clicked() {
                        export = Some(i);
                    }
                });
            });
        }
        if let Some(i) = pick {
            let vf = self.my_venues[i].clone();
            self.set_venue_file(&vf, now);
        }
        if let Some(i) = export {
            let vf = self.my_venues[i].clone();
            self.export_venue(&vf, now);
        }
        if let Some(i) = delete {
            let vf = self.my_venues.remove(i);
            if !self.test_mode {
                let _ = venue_lib::delete(&vf.venue.key);
            }
            self.notify(format!("Removed {} from My venues", vf.venue.name), now);
        }
        ui.add_space(2.0);
        if ui.add_sized([ui.available_width(), 30.0], egui::Button::new(RichText::new("➕ Add new theatre…").size(14.0).strong())).clicked() {
            self.wizard = Some(crate::wizard::Wizard::new(&self.project.venue, 1));
        }
        let mut save_rig = false;
        let mut save_plain = false;
        let mut import = false;
        let mut export_cur = false;
        ui.horizontal_wrapped(|ui| {
            ui.menu_button("💾 Save this venue ▸", |ui| {
                if ui.button("…with its rig (fly lines, lights, rigging, patch)").clicked() {
                    save_rig = true;
                    ui.close();
                }
                if ui.button("…dimensions only").clicked() {
                    save_plain = true;
                    ui.close();
                }
            });
            import = ui.button("📥 Import…").on_hover_text("Open a .venue.json file").clicked();
            export_cur = ui.button("📤 Export…").on_hover_text("Save this venue and its rig as a .venue.json file").clicked();
        });
        if save_rig || save_plain {
            let mut vf = self.current_as_file(save_rig);
            let k = &vf.venue.key;
            if !k.starts_with("user_") {
                // A preset or edited preset becomes a new venue of your own.
                let taken = self.taken_keys();
                vf.venue.key = venue_lib::unique_key(&vf.venue.name, &taken);
                if self.venues.iter().any(|v| v.name == vf.venue.name) {
                    vf.venue.name = format!("{} (mine)", vf.venue.name);
                }
            } else {
                vf.venue.key = k.trim_end_matches("_edited").to_string();
            }
            self.project.venue.key = vf.venue.key.clone();
            self.project.venue.name = vf.venue.name.clone();
            self.keep_venue(vf, now);
        }
        if import {
            self.import_venue(now);
        }
        if export_cur {
            let vf = self.current_as_file(true);
            self.export_venue(&vf, now);
        }
    }

    fn export_venue(&mut self, vf: &VenueFile, now: f64) {
        let name = format!("{}.venue.json", venue_lib::slug(&vf.venue.name));
        let Some(path) = rfd::FileDialog::new().add_filter("Stagecraft venue", &["json"]).set_file_name(name).save_file() else { return };
        match venue_lib::to_json(vf).and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string())) {
            Ok(_) => self.notify("Venue exported", now),
            Err(e) => self.notify(format!("Couldn't export the venue: {e}"), now),
        }
    }

    fn import_venue(&mut self, now: f64) {
        let Some(path) = rfd::FileDialog::new().add_filter("Stagecraft venue", &["json"]).pick_file() else { return };
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| venue_lib::from_json(&t)) {
            Ok(mut vf) => {
                if !vf.venue.key.starts_with("user_") || self.venues.iter().any(|v| v.key == vf.venue.key) {
                    let taken = self.taken_keys();
                    vf.venue.key = venue_lib::unique_key(&vf.venue.name, &taken);
                }
                // An imported venue with the same key replaces the saved one.
                self.keep_venue(vf.clone(), now);
                self.set_venue_file(&vf, now);
            }
            Err(e) => self.notify(format!("Couldn't open that venue: {e}"), now),
        }
    }
}
