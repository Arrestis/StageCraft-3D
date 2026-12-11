// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Structures that roll, turn, open and shut on cues. Cues never change the saved scene: the
//! show holds each structure where its last cue put it, until the stage is reset.

use crate::app::App;
use crate::compound::*;
use crate::model::*;
use crate::structbuild;
use std::collections::HashMap;

/// How a structure is set at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub at: Vec3,
    pub rot: f32,
    pub joints: HashMap<JointId, f32>,
    pub brakes: bool,
}

impl Pose {
    pub fn of(p: &Piece) -> Option<Pose> {
        let Some(s) = p.structure.as_deref() else {
            // Flats hinged to others go where those go.
            if p.hinged_to.is_some() {
                return None;
            }
            let mut joints: HashMap<JointId, f32> = HashMap::new();
            match &p.template {
                Some(t) => joints.extend(t.params.iter().filter(|q| crate::library::is_open_param(q)).map(|q| (q.key.clone(), q.value))),
                None => joints.extend(p.parts.iter().filter_map(|q| q.hinge.as_ref()).map(|h| (h.label.clone(), h.open_deg))),
            }
            return Some(Pose { at: Vec3 { x: p.pos[0], y: p.pos[1], z: p.pos[2] }, rot: p.rot, joints, brakes: false });
        };
        Some(Pose { at: structbuild::root_of(p), rot: p.rot, joints: s.joints.iter().map(|j| (j.id.clone(), j.current_value)).collect(), brakes: s.brakes_on() })
    }
    fn mix(&self, to: &Pose, k: f32) -> Pose {
        // Gentle at both ends.
        let k = k.clamp(0.0, 1.0);
        let e = k * k * (3.0 - 2.0 * k);
        let m = |a: f32, b: f32| a + (b - a) * e;
        let turn = (to.rot - self.rot + 540.0).rem_euclid(360.0) - 180.0;
        Pose {
            at: Vec3 { x: m(self.at.x, to.at.x), y: m(self.at.y, to.at.y), z: m(self.at.z, to.at.z) },
            rot: if k >= 1.0 { to.rot } else { self.rot + turn * e },
            joints: to.joints.iter().map(|(id, b)| (id.clone(), m(self.joints.get(id).copied().unwrap_or(*b), *b))).collect(),
            brakes: if k >= 1.0 { to.brakes } else { false },
        }
    }
    /// Set a piece this way.
    pub fn apply(&self, p: &mut Piece) {
        let Some(mut s) = p.structure.as_deref().cloned() else {
            if let Some(t) = &p.template {
                let todo: Vec<(String, f32)> = self.joints.iter().filter(|(k, v)| (t.get(k) - **v).abs() > 1e-4).map(|(k, v)| (k.clone(), *v)).collect();
                for (k, v) in todo {
                    crate::library::set_param(p, &k, v);
                }
            } else {
                for h in p.parts.iter_mut().filter_map(|q| q.hinge.as_mut()) {
                    if let Some(v) = self.joints.get(&h.label) {
                        h.open_deg = *v;
                    }
                }
            }
            p.pos = [self.at.x, self.at.y, self.at.z];
            p.rot = self.rot;
            return;
        };
        for (id, v) in &self.joints {
            if let Some(j) = s.joint_mut(id) {
                j.set(*v);
            }
        }
        if let Some(c) = &mut s.caster_base {
            c.brakes_locked = self.brakes;
        }
        structbuild::stand(p, s, self.at, self.rot);
    }
}

/// What cues call a piece.
pub fn key(p: &Piece) -> StructureId {
    p.structure.as_ref().map(|s| s.id.clone()).unwrap_or_else(|| format!("piece-{}", p.id))
}

/// A structure the show is holding or moving.
#[derive(Clone, Debug)]
pub struct Held {
    pub from: Pose,
    pub to: Pose,
    pub t: f32,
    pub dur: f32,
    /// The piece as saved when the show took hold of it.
    saved: Pose,
    /// The cue that moves it.
    pub cue: CueId,
}

impl Held {
    pub fn now(&self) -> Pose {
        self.from.mix(&self.to, if self.dur <= 0.0 { 1.0 } else { self.t / self.dur })
    }
    pub fn stop(&mut self) {
        self.to = self.now();
        self.t = self.dur;
    }
    pub fn moving(&self) -> bool {
        self.t < self.dur
    }
}

/// Where a piece is and what's open, to go to on a cue.
pub fn record(p: &Piece, cue: &str) -> StructureCueState {
    let s = p.structure.as_deref();
    let wheels = s.and_then(|s| s.caster_base.as_ref()).map(|c| c.enabled).unwrap_or(false);
    StructureCueState {
        cue_id: cue.into(),
        structure_id: key(p),
        position_m: Pose::of(p).map(|x| x.at),
        rotation_y_deg: Some(p.rot),
        brakes_locked: wheels.then_some(true),
        joint_targets: match s {
            Some(s) => s.joints.iter().map(|j| JointTarget { joint_id: j.id.clone(), target_value: j.current_value }).collect(),
            None => Pose::of(p).map(|x| x.joints.into_iter().map(|(joint_id, target_value)| JointTarget { joint_id, target_value }).collect()).unwrap_or_default(),
        },
        transition_sec: 4.0,
    }
}

/// Where a cue takes a structure from how it is now. Also says if the brakes held it back.
pub fn goal(now: &Pose, c: &StructureCueState) -> (Pose, bool) {
    let mut to = now.clone();
    let stuck = now.brakes && c.brakes_locked.is_none();
    let wants = c.position_m.map(|p| p != now.at).unwrap_or(false) || c.rotation_y_deg.map(|r| r != now.rot).unwrap_or(false);
    if !stuck {
        to.at = c.position_m.unwrap_or(now.at);
        to.rot = c.rotation_y_deg.unwrap_or(now.rot);
    }
    to.brakes = c.brakes_locked.unwrap_or(now.brakes);
    for t in &c.joint_targets {
        if let Some(v) = to.joints.get_mut(&t.joint_id) {
            *v = t.target_value;
        }
    }
    (to, stuck && wants)
}

impl App {
    /// A cue fired: move the structures it moves.
    pub fn structure_cue(&mut self, cue: &str, wait: f32, now: f64) {
        let todo: Vec<StructureCueState> = self.project.structure_cues.iter().filter(|c| c.cue_id == cue).cloned().collect();
        for c in todo {
            self.start_structure_move(&c, wait, now);
        }
    }

    pub fn start_structure_move(&mut self, c: &StructureCueState, wait: f32, now: f64) {
        let Some(saved) = self.state().pieces.iter().find(|p| key(p) == c.structure_id).and_then(Pose::of) else { return };
        let from = self.show_rt.structs.get(&c.structure_id).map(|h| h.now()).unwrap_or_else(|| saved.clone());
        let (to, stuck) = goal(&from, c);
        if stuck {
            self.notify("Its brakes are on, so it stayed where it is", now);
        }
        self.show_rt.structs.insert(c.structure_id.clone(), Held { from, to, t: -wait.max(0.0), dur: c.transition_sec.max(0.0), saved, cue: c.cue_id.clone() });
    }

    /// Every frame: carry the moves on, and let go of anything that's been changed by hand.
    pub fn structures_frame(&mut self, ctx: &egui::Context, dt: f32) {
        if self.show_rt.structs.is_empty() {
            return;
        }
        let poses: HashMap<StructureId, Pose> = self.state().pieces.iter().filter_map(|p| Some((key(p), Pose::of(p)?))).collect();
        self.show_rt.structs.retain(|id, h| poses.get(id) == Some(&h.saved));
        let engine = &self.show_rt.engine;
        for h in self.show_rt.structs.values_mut() {
            let paused = h.cue.parse().map(|id| engine.status(id).0 == stagecraft_showcontrol::engine::CueState::Paused).unwrap_or(false);
            if h.moving() && !paused {
                h.t += dt;
                ctx.request_repaint();
            }
        }
    }

    /// Show the held structures in a copy of the project.
    pub fn show_structures(&self, p: &mut Project) {
        let cur = p.current.min(p.scenes.len() - 1);
        for q in &mut p.scenes[cur].state.pieces {
            if let Some(h) = self.show_rt.structs.get(&key(q)) {
                h.now().apply(q);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece() -> Piece {
        let mut s = StageObject::starter();
        s.id = "structure-1".into();
        let mut p = crate::library::make_piece(&s.item(), 1, [1.0, 0.0, -2.0]);
        structbuild::change(&mut p, s);
        p
    }
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.002
    }

    #[test]
    fn the_starter_is_the_house_that_was_asked_for() {
        let p = piece();
        let s = p.structure.as_deref().unwrap();
        assert_eq!((s.dimensions.width_m, s.dimensions.depth_m, s.dimensions.height_m), (2.0, 1.5, 2.0));
        assert!(s.porch.is_some() && s.caster_base.as_ref().unwrap().enabled);
        assert_eq!(s.joints.len(), 3, "a door, a hinged wall and a sliding window");
        assert!(parts_bounds(&p.parts).0[1].abs() < 0.001, "its wheels are on the floor");
    }

    #[test]
    fn every_roof_swaps_in_place() {
        let mut p = piece();
        let at = structbuild::root_of(&p);
        for k in RoofStyle::ALL {
            for side in [false, true] {
                let mut s = p.structure.as_deref().unwrap().clone();
                (s.roof.active_style, s.roof.pitch_deg, s.roof.ridge_along_width) = (k, k.usual_pitch(), side);
                structbuild::change(&mut p, s);
                let b = structbuild::root_of(&p);
                assert!(near(at.x, b.x) && near(at.z, b.z), "{}: {at:?} then {b:?}", k.label());
                assert!(p.parts.iter().all(|q| q.size.iter().chain(&q.offset).all(|v| v.is_finite())), "{}", k.label());
                assert!(p.size[1] > 2.2 && p.size[1] < 5.0, "{} is {} m high", k.label(), p.size[1]);
            }
        }
    }

    #[test]
    fn doors_and_drawers_move_without_moving_the_house() {
        let mut p = piece();
        p.rot = 30.0;
        let mut s = p.structure.as_deref().unwrap().clone();
        s.add(NewPart::Drawer, CardinalSide::Back);
        structbuild::change(&mut p, s);
        let at = structbuild::root_of(&p);
        assert!(crate::library::has_moving_parts(&p) && !crate::library::is_open(&p));
        crate::library::toggle_open(&mut p);
        assert!(crate::library::is_open(&p));
        let b = structbuild::root_of(&p);
        assert!(near(at.x, b.x) && near(at.z, b.z), "{at:?} then {b:?}");
        // The front door's far edge swings out towards the audience.
        let s = p.structure.as_deref().unwrap();
        let (parts, _) = s.made();
        let leaf = parts.iter().find(|q| q.hinge.as_ref().map(|h| h.label == "Door").unwrap_or(false)).unwrap();
        let size = crate::math::V3::from_arr(leaf.size);
        let e = crate::scene::swing_point(crate::math::v3(size.x * 0.5, 0.0, 0.0), size, leaf.hinge.as_ref().unwrap());
        assert!(e.z > 0.4, "outwards: {}", e.z);
    }

    #[test]
    fn cues_roll_it_and_brakes_hold_it() {
        let p = piece();
        let here = Pose::of(&p).unwrap();
        let mut c = record(&p, "7");
        c.position_m = Some(Vec3 { x: here.at.x + 2.0, ..here.at });
        c.joint_targets[0].target_value = 90.0;
        let (to, stuck) = goal(&here, &c);
        assert!(!stuck && to.brakes && near(to.at.x, here.at.x + 2.0));
        let half = here.mix(&to, 0.5);
        assert!(near(half.at.x, here.at.x + 1.0) && !half.brakes, "rolling, brakes off");
        assert!(near(half.joints[&c.joint_targets[0].joint_id], 45.0));
        // Brakes on, and the cue doesn't take them off.
        let locked = Pose { brakes: true, ..here.clone() };
        c.brakes_locked = None;
        let (to, stuck) = goal(&locked, &c);
        assert!(stuck && to.at == here.at);
        // Put it on the stage that way.
        let mut q = p.clone();
        let mut pose = here.clone();
        pose.at.x += 2.0;
        pose.apply(&mut q);
        assert!(near(structbuild::root_of(&q).x, here.at.x + 2.0));
    }

    #[test]
    fn it_stays_on_its_track_and_saves() {
        let mut p = piece();
        let mut s = p.structure.as_deref().unwrap().clone();
        s.caster_base.as_mut().unwrap().travel_bounds = Some(FloorBounds { min_x_m: -1.0, max_x_m: 0.5, min_z_m: -3.0, max_z_m: -1.0 });
        structbuild::change(&mut p, s);
        assert!(near(structbuild::root_of(&p).x, 0.5));
        let back: Piece = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn roofs_are_suggested_with_a_reason() {
        let mut s = StageObject::starter();
        assert_eq!(s.suggest_roofs()[0].style, RoofStyle::GablePitched);
        s.name = "Old barn".into();
        assert_eq!(s.suggest_roofs()[0].style, RoofStyle::GambrelBarn);
        assert!(s.suggest_roofs().iter().all(|r| !r.reason.is_empty()));
    }

    /// Every roof, shut and open, to look over by eye: `cargo test structure_sheet -- --ignored`
    /// (saved in target/sheets).
    #[test]
    #[ignore]
    fn structure_sheet() {
        let (w, h) = (360usize, 330usize);
        let mut sheet = image::RgbaImage::new((w * 5) as u32, (h * 4) as u32);
        for i in 0..20 {
            let mut s = StageObject::starter();
            let k = RoofStyle::ALL[(i % 10).min(8)];
            (s.roof.active_style, s.roof.pitch_deg) = (k, k.usual_pitch());
            if i % 10 == 9 {
                s.roof.ridge_along_width = true;
                s.porch.as_mut().unwrap().include_in_roof_span = false;
                s.porch.as_mut().unwrap().step_height_m = 0.4;
                s.roof.active_style = RoofStyle::GablePitched;
                s.add(NewPart::Drawer, CardinalSide::Left);
                s.add(NewPart::Window, CardinalSide::Front);
            }
            if i >= 10 {
                s.add(NewPart::Drawer, CardinalSide::Left);
                s.add(NewPart::Chandelier, CardinalSide::Front);
                s.toggle_open();
            }
            s.refresh();
            let img = crate::textpanel::picture(&s.item(), if i >= 10 { -35.0 } else { 30.0 }, w, h);
            for (n, p) in img.pixels.iter().enumerate() {
                sheet.put_pixel(((i % 5) * w + n % w) as u32, ((i / 5) * h + n / w) as u32, image::Rgba(p.to_array()));
            }
        }
        std::fs::create_dir_all("target/sheets").unwrap();
        sheet.save("target/sheets/structures.png").unwrap();
    }
}
