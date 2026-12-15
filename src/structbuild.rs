// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From a compound structure to set-piece blocks, and putting it on the stage.

use crate::compound::*;
use crate::math::*;
use crate::model::*;
use crate::textobj;
use stagecraft_objectgen as gen;

const WALL_T: f32 = 0.05;
const TRIM: [u8; 3] = [235, 230, 220];
const BRASS: [u8; 3] = [200, 170, 90];
const TIMBER: [u8; 3] = [110, 76, 48];
const DARK: [u8; 3] = [40, 40, 44];

/// A practical light in a structure: where (in the structure's own space), its colour and level.
pub struct Practical {
    pub at: [f32; 3],
    pub color: [f32; 3],
    pub level: f32,
}

fn pt(shape: Shape, offset: [f32; 3], size: [f32; 3], color: [u8; 3], m: Material) -> Part {
    Part { shape, offset, size: size.map(|s| s.max(0.004)), rot: 0.0, color: Some(color), material: Some(m), hinge: None, opacity: 1.0, glow: 0.0, pattern: Default::default(), shine: None, paint: None }
}
fn bx(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: [u8; 3]) -> Part {
    pt(Shape::Box, [x, y, z], [w, h, d], c, Material::PaintedWood)
}
/// Turn parts about the middle, then move them.
fn placed(mut v: Vec<Part>, at: [f32; 3], rot: f32) -> Vec<Part> {
    for p in &mut v {
        let o = v3(p.offset[0], p.offset[1], p.offset[2]).rot_y(rot);
        p.offset = [o.x + at[0], o.y + at[1], o.z + at[2]];
        p.rot += rot;
    }
    v
}
fn side_rot(s: CardinalSide) -> f32 {
    match s {
        CardinalSide::Back => 180.0,
        CardinalSide::Left => -90.0,
        CardinalSide::Right => 90.0,
        _ => 0.0,
    }
}
fn face(s: CardinalSide) -> gen::Face {
    match s {
        CardinalSide::Front => gen::Face::Front,
        CardinalSide::Back => gen::Face::Back,
        CardinalSide::Left => gen::Face::Left,
        CardinalSide::Right => gen::Face::Right,
        CardinalSide::Top => gen::Face::Top,
        CardinalSide::Bottom => gen::Face::Bottom,
    }
}

/// The colour of a gel by its code ("L201"), or warm white.
fn gel(code: &Option<String>) -> [f32; 3] {
    let c = code.as_deref().unwrap_or("").trim().to_uppercase();
    GEL_LIBRARY.iter().find(|(n, _)| !c.is_empty() && n.to_uppercase().split_whitespace().next() == Some(c.as_str())).map(|g| g.1).unwrap_or([1.0, 0.8, 0.55])
}

impl StageObject {
    /// Height of its floor: up on its wheels, if it has any.
    pub fn lift(&self) -> f32 {
        self.caster_base.as_ref().filter(|c| c.enabled).map(|c| c.wheel_radius_m * 2.0 + 0.1).unwrap_or(0.0)
    }
    pub fn len(&self, s: CardinalSide) -> f32 {
        if matches!(s, CardinalSide::Left | CardinalSide::Right) { self.dimensions.depth_m } else { self.dimensions.width_m }
    }
    /// A piece of wall on a side.
    pub fn wall_block(&self, s: CardinalSide, u: f32, y: f32, w: f32, h: f32) -> Part {
        Part { rot: side_rot(s), ..pt(Shape::Box, self.on(s, u, y, -WALL_T * 0.5), [w, h, WALL_T], TRIM, Material::PaintedWood) }
    }
    /// How far a side is from the middle.
    fn out(&self, s: CardinalSide) -> f32 {
        match s {
            CardinalSide::Front | CardinalSide::Back => self.dimensions.depth_m * 0.5,
            CardinalSide::Left | CardinalSide::Right => self.dimensions.width_m * 0.5,
            _ => 0.0,
        }
    }
    /// A point on a side (along it, up, outwards) in the structure's own space.
    fn on(&self, s: CardinalSide, u: f32, y: f32, out: f32) -> [f32; 3] {
        let y = y + if s == CardinalSide::Top { self.dimensions.height_m } else { 0.0 };
        let p = v3(u, y, self.out(s) + out).rot_y(side_rot(s));
        [p.x, p.y, p.z]
    }
    /// Where a part is, and which way it faces.
    fn spot(&self, p: &ScenicPart) -> ([f32; 3], f32) {
        let o = p.local_offset_m;
        match p.side {
            Some(s) => (self.on(s, o.x, o.y, o.z), side_rot(s)),
            None => ([o.x, o.y, o.z], 0.0),
        }
    }

    /// Keep everything sensible: sizes in range, parts on their walls, joints where their parts
    /// are, and the roof suggestions up to date.
    pub fn refresh(&mut self) {
        let ok = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.max(lo).min(hi.max(lo)) } else { lo };
        let dm = &mut self.dimensions;
        (dm.width_m, dm.height_m, dm.depth_m) = (ok(dm.width_m, 0.3, 15.0), ok(dm.height_m, 0.3, 10.0), ok(dm.depth_m, 0.3, 15.0));
        let h = self.dimensions.height_m;
        if let Some(c) = &mut self.caster_base {
            c.wheel_count = c.wheel_count.clamp(3, 12);
            c.wheel_radius_m = ok(c.wheel_radius_m, 0.02, 0.3);
            if let Some(b) = &mut c.travel_bounds {
                (b.min_x_m, b.max_x_m) = (b.min_x_m.min(b.max_x_m), b.max_x_m.max(b.min_x_m));
                (b.min_z_m, b.max_z_m) = (b.min_z_m.min(b.max_z_m), b.max_z_m.max(b.min_z_m));
            }
        }
        if let Some(p) = &mut self.porch {
            if matches!(p.side, CardinalSide::Top | CardinalSide::Bottom) {
                p.side = CardinalSide::Front;
            }
            p.depth_m = ok(p.depth_m, 0.2, 5.0);
            p.column_count = p.column_count.min(10);
            p.step_height_m = ok(p.step_height_m, 0.0, h * 0.6);
        }
        self.roof.pitch_deg = ok(self.roof.pitch_deg, 0.0, 75.0);
        self.roof.overhang_m = ok(self.roof.overhang_m, 0.0, 1.5);
        let porch = self.porch.as_ref().map(|p| (p.side, p.step_height_m));
        for i in 0..self.parts.len() {
            let side = self.parts[i].side;
            let len = side.map(|s| self.len(s)).unwrap_or(30.0);
            let panel = self.panel(i);
            let p = &mut self.parts[i];
            let d = &mut p.dimensions;
            (d.width_m, d.height_m, d.depth_m) = (ok(d.width_m, 0.02, len), ok(d.height_m, 0.02, 12.0), ok(d.depth_m, 0.01, 10.0));
            match p.kind {
                ScenicPartKind::WallFlat { is_hinged_flat: true } if side.is_some() => {
                    // A hinged wall fills the side, or shares it with others.
                    if let Some((w, hh, x, ..)) = panel {
                        (d.width_m, d.height_m) = (w, hh);
                        p.local_offset_m = Vec3 { x, y: 0.0, z: 0.0 };
                    }
                }
                ScenicPartKind::Door { .. } | ScenicPartKind::Window { .. } | ScenicPartKind::Drawer { .. } if side.is_some() => {
                    d.width_m = d.width_m.min((len - 0.16).max(0.05));
                    d.height_m = d.height_m.min((h - 0.08).max(0.05));
                    let room = ((len - 0.16 - d.width_m) * 0.5).max(0.0);
                    p.local_offset_m.x = ok(p.local_offset_m.x, -room, room);
                    // A door onto the porch stands on its deck.
                    let deck = porch.filter(|q| Some(q.0) == side && matches!(p.kind, ScenicPartKind::Door { .. })).map(|q| q.1).unwrap_or(0.0);
                    d.height_m = d.height_m.min((h - 0.06 - deck).max(0.05));
                    p.local_offset_m.y = ok(p.local_offset_m.y.max(deck), 0.0, (h - 0.06 - d.height_m).max(0.0));
                    p.local_offset_m.z = 0.0;
                }
                _ => {
                    let o = &mut p.local_offset_m;
                    (o.x, o.y, o.z) = (ok(o.x, -15.0, 15.0), ok(o.y, 0.0, 12.0), ok(o.z, -15.0, 15.0));
                }
            }
            if let ScenicPartKind::Drawer { front_panel_height_m } = &mut p.kind {
                *front_panel_height_m = d.height_m;
            }
            // Joints follow their parts.
            let p = self.parts[i].clone();
            let (at, r) = self.spot(&p);
            let Some(id) = &p.joint_id else { continue };
            let motion = match p.kind {
                ScenicPartKind::Door { swing_inward, .. } => {
                    let e = v3(-p.dimensions.width_m * 0.5, 0.0, 0.0).rot_y(r);
                    Some(JointMotion::Hinge { pivot_local_m: Vec3 { x: at[0] + e.x, y: at[1], z: at[2] + e.z }, axis: Vec3 { x: 0.0, y: if swing_inward { 1.0 } else { -1.0 }, z: 0.0 }, min_deg: 0.0, max_deg: 110.0 })
                }
                ScenicPartKind::WallFlat { is_hinged_flat: true } => {
                    let (right, max) = panel.map(|p| (p.3, p.4)).unwrap_or((false, 170.0));
                    let k = if right { 1.0 } else { -1.0 };
                    let e = v3(k * p.dimensions.width_m * 0.5, 0.0, 0.0).rot_y(r);
                    Some(JointMotion::Hinge { pivot_local_m: Vec3 { x: at[0] + e.x, y: at[1], z: at[2] + e.z }, axis: Vec3 { x: 0.0, y: k, z: 0.0 }, min_deg: 0.0, max_deg: max })
                }
                ScenicPartKind::Drawer { .. } => {
                    let o = v3(0.0, 0.0, 1.0).rot_y(r);
                    Some(JointMotion::LinearSlide { axis: Vec3 { x: o.x, y: 0.0, z: o.z }, min_travel_m: 0.0, max_travel_m: p.dimensions.depth_m * 0.85 })
                }
                ScenicPartKind::Window { sliding: true } => {
                    let o = v3(1.0, 0.0, 0.0).rot_y(r);
                    Some(JointMotion::LinearSlide { axis: Vec3 { x: o.x, y: 0.0, z: o.z }, min_travel_m: 0.0, max_travel_m: p.dimensions.width_m * 0.46 })
                }
                _ => None,
            };
            if let (Some(m), Some(j)) = (motion, self.joints.iter_mut().find(|j| &j.id == id)) {
                j.motion = m;
                j.label = p.label.clone();
                let (lo, hi) = j.range();
                j.open_value = match j.motion {
                    JointMotion::LinearSlide { .. } => hi,
                    JointMotion::Hinge { .. } => j.open_value.clamp(lo, hi),
                };
                let v = j.current_value;
                j.set(v);
            }
        }
        self.roof.suggested_styles = self.suggest_roofs();
    }

    /// Move parts the way their joint is.
    fn jointed(&self, v: &mut [Part], id: &Option<JointId>) {
        let Some(j) = id.as_ref().and_then(|id| self.joints.iter().find(|j| &j.id == id)) else { return };
        for p in v {
            match &j.motion {
                JointMotion::LinearSlide { axis, .. } => {
                    p.offset[0] += axis.x * j.current_value;
                    p.offset[1] += axis.y * j.current_value;
                    p.offset[2] += axis.z * j.current_value;
                }
                JointMotion::Hinge { pivot_local_m: q, axis, max_deg, .. } => {
                    let rel = v3(q.x - p.offset[0], q.y - p.offset[1], q.z - p.offset[2]).rot_y(-p.rot);
                    // Upright hinges turn; level ones lift like a lid.
                    let lid = axis.x.abs() > axis.y.abs();
                    let sign = if lid { axis.x } else { axis.y }.signum();
                    p.hinge = Some(Hinge { side: if lid { 0 } else { 1 }, open_deg: j.current_value * sign, outwards: true, max_deg: *max_deg, label: j.label.clone(), pivot: Some([rel.x, rel.y, rel.z]), slide: 0.0 });
                }
            }
        }
    }

    /// How bright a practical is (0..1): its linked stage light's level, or its own.
    fn level(&self, p: &ScenicPart, lit: &dyn Fn(&str) -> Option<f32>) -> f32 {
        let ScenicPartKind::PracticalLight { lighting_patch_id, intensity_pct, .. } = &p.kind else { return 0.0 };
        let own = (intensity_pct / 100.0).clamp(0.0, 1.0);
        lighting_patch_id.as_deref().filter(|s| !s.trim().is_empty()).and_then(lit).unwrap_or(own)
    }

    /// All of it as blocks, in its own space. `lit` = the live level of a light in the plot.
    pub fn blocks(&self, lit: &dyn Fn(&str) -> Option<f32>) -> Vec<Part> {
        let mut v = self.body();
        for p in &self.parts {
            let mut k = self.part_blocks(p, self.level(p, lit));
            let (at, r) = self.spot(p);
            let (c, m) = (p.surface.rgb(), p.surface.material());
            for q in k.iter_mut().filter(|q| q.color == Some(c) && q.material == Some(m)) {
                p.surface.paint(q);
            }
            k = placed(k, at, r);
            self.jointed(&mut k, &p.joint_id);
            v.extend(k);
        }
        v.extend(self.porch_blocks());
        v.extend(self.roof_blocks());
        let up = self.lift();
        for p in &mut v {
            p.offset[1] += up;
        }
        v.extend(self.wheels());
        v
    }

    /// Where its practical lights shine from.
    pub fn practicals(&self, lit: &dyn Fn(&str) -> Option<f32>) -> Vec<Practical> {
        let mut v = Vec::new();
        for p in &self.parts {
            if let ScenicPartKind::PracticalLight { fixture_type, gel_code, .. } = &p.kind {
                let (at, r) = self.spot(p);
                let (y, out) = match fixture_type {
                    PracticalFixtureType::Chandelier => (0.2, 0.0),
                    PracticalFixtureType::WallSconce => (p.dimensions.height_m * 0.5, 0.22),
                    PracticalFixtureType::TableLamp => (p.dimensions.height_m * 0.8, 0.0),
                };
                let o = v3(0.0, 0.0, out).rot_y(r);
                v.push(Practical { at: [at[0] + o.x, at[1] + y + self.lift(), at[2] + o.z], color: gel(gel_code), level: self.level(p, lit) });
            }
        }
        v
    }

    /// The four walls, cut for doors and windows; a side with a hinged wall is left open.
    fn body(&self) -> Vec<Part> {
        let Dimensions3D { width_m: w, height_m: h, depth_m: d } = self.dimensions;
        let mut u = gen::Unit::new(gen::Base::Box);
        (u.w, u.d, u.h, u.wall_t) = (w, d, h, WALL_T);
        for p in &self.parts {
            let Some(s) = p.side else { continue };
            match p.kind {
                ScenicPartKind::WallFlat { is_hinged_flat: true } if CardinalSide::WALLS.contains(&s) => {
                    u.open.push(face(s));
                    u.hollow = true;
                }
                ScenicPartKind::Door { .. } | ScenicPartKind::Window { .. } if CardinalSide::WALLS.contains(&s) => {
                    let mut o = gen::Opening::new(gen::OpeningKind::Doorway, face(s));
                    (o.w, o.h, o.x, o.sill, o.frame) = (p.dimensions.width_m, p.dimensions.height_m, p.local_offset_m.x, p.local_offset_m.y, true);
                    u.openings.push(o);
                }
                _ => {}
            }
        }
        for k in &self.walls {
            match k.slot {
                WallSlot::OpenSide => {
                    u.open.push(face(k.side));
                    u.hollow = true;
                }
                WallSlot::ArchOpening { width_m, height_m } => {
                    let mut o = gen::Opening::new(gen::OpeningKind::Doorway, face(k.side));
                    (o.w, o.h, o.arched) = (width_m, height_m, true);
                    u.openings.push(o);
                }
                _ => {}
            }
        }
        // Different colours on different sides need separate walls.
        u.hollow |= !u.openings.is_empty() || !self.surfaces.sides.is_empty();
        if matches!(self.roof.active_style, RoofStyle::OpenTrussPergola) && u.hollow {
            u.open.push(gen::Face::Top);
        }
        let open = u.open.clone();
        u.openings.retain(|o| !open.contains(&o.face));
        let mut r = gen::Recipe { prompt: String::new(), name: String::new(), units: vec![u], spot: None, mirror: [false; 3] };
        r.fit();
        let mut v: Vec<Part> = gen::build(&r).iter().map(textobj::part).collect();
        // The finish of each side.
        for q in v.iter_mut().filter(|q| q.color.is_none()) {
            let top = q.size[1] <= WALL_T * 1.5 && q.offset[1] > h * 0.5;
            let side = match (top, q.rot.round() as i32) {
                (true, _) => CardinalSide::Top,
                (_, 180) => CardinalSide::Back,
                (_, -90) => CardinalSide::Left,
                (_, 90) => CardinalSide::Right,
                _ => CardinalSide::Front,
            };
            if let Some(f) = self.surfaces.side(side).or(self.surfaces.default.as_ref()) {
                f.paint(q);
            }
        }
        v.extend(self.hinged_surrounds());
        // A floor, where you can see in.
        if r.units[0].hollow {
            v.push(bx(0.0, 0.0, 0.0, w - 0.02, 0.02, d - 0.02, TIMBER));
        }
        v
    }

    /// One part, facing the audience, its foot in the middle at the origin.
    fn part_blocks(&self, p: &ScenicPart, level: f32) -> Vec<Part> {
        let Dimensions3D { width_m: w, height_m: h, depth_m: d } = p.dimensions;
        let (c, m) = (p.surface.rgb(), p.surface.material());
        let on = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| pt(Shape::Box, [x, y, z], [w, h, d], c, m);
        let dark = c.map(|x| x.saturating_sub(24));
        let mut v = Vec::new();
        let z = -WALL_T * 0.5;
        match &p.kind {
            ScenicPartKind::WallFlat { is_hinged_flat } => {
                v.push(on(0.0, 0.0, if *is_hinged_flat { z } else { d * 0.5 }, w, h, d));
                if *is_hinged_flat {
                    for y in [0.15, 0.5, 0.85] {
                        v.push(pt(Shape::Cylinder, [-w * 0.5, h * y - 0.06, 0.0], [0.03, 0.12, 0.03], [150, 150, 158], Material::Metal));
                    }
                }
            }
            ScenicPartKind::Door { has_handle, .. } => {
                v.push(on(0.0, 0.01, z, w - 0.02, h - 0.02, 0.04));
                for (y, hh) in [(0.1, 0.32), (0.52, 0.38)] {
                    v.push(bx(0.0, h * y, z + 0.022, w * 0.66, h * hh, 0.01, dark));
                }
                if *has_handle {
                    v.push(pt(Shape::Box, [w * 0.5 - 0.1, (h * 0.5).min(1.0), z], [0.03, 0.1, 0.13], BRASS, Material::Metal));
                }
            }
            ScenicPartKind::Window { sliding } => {
                if *sliding {
                    // The left pane slides over the right one; this is the one that moves.
                    v.extend(sash(-w * 0.25, w * 0.52, h, z + 0.012, c));
                } else {
                    v.extend(sash(0.0, w, h, z, c));
                }
            }
            ScenicPartKind::Drawer { front_panel_height_m: fh } => {
                v.push(on(0.0, 0.0, 0.012, w, *fh, 0.025));
                v.push(bx(0.0, fh * 0.12, 0.026, w * 0.86, fh * 0.76, 0.008, dark));
                v.push(pt(Shape::Box, [0.0, fh * 0.45, 0.05], [w * 0.2, 0.02, 0.04], BRASS, Material::Metal));
                let t = 0.015;
                v.push(bx(0.0, 0.02, -d * 0.5, w - 0.04, t, d, TIMBER));
                for s in [-1.0, 1.0] {
                    v.push(bx(s * (w * 0.5 - 0.03), 0.02, -d * 0.5, t, fh * 0.7, d, TIMBER));
                }
                v.push(bx(0.0, 0.02, -d, w - 0.04, fh * 0.7, t, TIMBER));
            }
            ScenicPartKind::Column { profile } => v.extend(column(*profile, w, h, c, m)),
            ScenicPartKind::PracticalLight { fixture_type, gel_code, .. } => {
                let g = gel(gel_code);
                let shade = g.map(|x| (110.0 + 140.0 * x * level.max(0.15)) as u8);
                let bulb = |shape, at, size| Part { glow: level, ..pt(shape, at, size, shade, Material::Fabric) };
                match fixture_type {
                    PracticalFixtureType::Chandelier => {
                        let r = w * 0.5;
                        v.push(pt(Shape::Cylinder, [0.0, 0.0, 0.0], [0.03, h, 0.03], c, m));
                        v.push(pt(Shape::Arc(0.9, 360.0), [0.0, h * 0.25, 0.0], [w, 0.03, w], c, m));
                        for a in 0..2 {
                            v.push(Part { rot: a as f32 * 90.0, ..pt(Shape::Box, [0.0, h * 0.25, 0.0], [w * 0.96, 0.02, 0.02], c, m) });
                        }
                        for i in 0..8 {
                            let (s, co) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                            let (x, zz) = (s * r * 0.95, co * r * 0.95);
                            v.push(pt(Shape::Cylinder, [x, h * 0.28, zz], [0.03, 0.08, 0.03], [240, 232, 214], Material::Fabric));
                            v.push(bulb(Shape::Cone, [x, h * 0.28 + 0.08, zz], [0.035, 0.07, 0.035]));
                        }
                    }
                    PracticalFixtureType::WallSconce => {
                        v.push(pt(Shape::Box, [0.0, 0.0, 0.015], [w * 0.5, h * 0.7, 0.03], c, m));
                        v.push(pt(Shape::Box, [0.0, h * 0.25, 0.07], [0.02, 0.02, 0.12], c, m));
                        v.push(bulb(Shape::Taper(0.6), [0.0, h * 0.3, 0.12], [w, h * 0.65, w]));
                    }
                    PracticalFixtureType::TableLamp => {
                        v.push(pt(Shape::Cylinder, [0.0, 0.0, 0.0], [w * 0.5, 0.03, w * 0.5], c, m));
                        v.push(pt(Shape::Cylinder, [0.0, 0.0, 0.0], [0.03, h * 0.65, 0.03], c, m));
                        v.push(bulb(Shape::Taper(0.6), [0.0, h * 0.55, 0.0], [w, h * 0.45, w]));
                    }
                }
            }
            ScenicPartKind::CustomMeshRef { asset_key } => {
                if let Some(i) = gen::lexicon::find(&asset_key.to_lowercase()) {
                    let mut e = crate::assembly::Element::new(gen::Unit::of_term(i));
                    (e.unit.w, e.unit.h, e.unit.d) = (w, h, d);
                    e.fit();
                    v = e.parts();
                    let (_, hi) = parts_bounds(&v);
                    // Against the wall, if it's on one.
                    if p.side.map(|s| CardinalSide::WALLS.contains(&s)).unwrap_or(false) {
                        for q in &mut v {
                            q.offset[2] += hi[2];
                        }
                    }
                } else {
                    v.push(on(0.0, 0.0, 0.0, w, h, d));
                }
            }
        }
        v
    }

    fn column_style(&self) -> ColumnStyle {
        self.parts.iter().find_map(|p| if let ScenicPartKind::Column { profile } = p.kind { Some(profile) } else { None }).unwrap_or(ColumnStyle::TurnedBaluster)
    }

    fn porch_blocks(&self) -> Vec<Part> {
        let Some(p) = &self.porch else { return Vec::new() };
        let h = self.dimensions.height_m;
        let w = p.width_m.unwrap_or(self.len(p.side)).max(0.3);
        let (d, y) = (p.depth_m, p.step_height_m.max(0.03));
        let mut v = vec![pt(Shape::Box, [0.0, 0.0, d * 0.5], [w, y, d], TIMBER, Material::Timber)];
        if y > 0.2 {
            let n = (y / 0.18).round().clamp(1.0, 12.0);
            let run = n * 0.26;
            v.push(pt(Shape::Stairs(n as u8), [0.0, 0.0, d + run * 0.5], [(w * 0.5).min(1.2), y * n / (n + 1.0), run], TIMBER, Material::Timber));
        }
        let n = p.column_count as usize;
        let cw = 0.13;
        for i in 0..n {
            let x = if n < 2 { 0.0 } else { (i as f32 / (n - 1) as f32 - 0.5) * (w - cw * 1.3) };
            v.extend(placed(column(self.column_style(), cw, h - y, TRIM, Material::PaintedWood), [x, y, d - cw * 0.7], 0.0));
        }
        v.push(bx(0.0, h - 0.1, d - cw * 0.7, w, 0.1, 0.1, TRIM));
        if let Some(r) = p.roof.as_ref().filter(|_| !p.include_in_roof_span) {
            v.extend(placed(Self::roof_parts(r, w, d), [0.0, h, d * 0.5], 0.0));
        } else if !p.include_in_roof_span {
            // A little roof of its own, leaning against the wall.
            let rise = (d * 0.3).min(h * 0.2);
            let (c, m) = (self.roof.cladding.rgb(), self.roof.cladding.material());
            v.push(pt(Shape::Slant(0.06 / (rise + 0.06)), [0.0, h, d * 0.5 + 0.05], [w + 0.16, rise + 0.06, d + 0.1], c, m));
        }
        let at = self.on(p.side, 0.0, 0.0, 0.0);
        placed(v, at, side_rot(p.side))
    }

    /// What the roof has to cover: middle (x, z), width and depth.
    fn roof_span(&self) -> (f32, f32, f32, f32) {
        let Dimensions3D { width_m: w, depth_m: d, .. } = self.dimensions;
        match &self.porch {
            Some(p) if p.include_in_roof_span => match p.side {
                CardinalSide::Back => (0.0, -p.depth_m * 0.5, w, d + p.depth_m),
                CardinalSide::Left => (-p.depth_m * 0.5, 0.0, w + p.depth_m, d),
                CardinalSide::Right => (p.depth_m * 0.5, 0.0, w + p.depth_m, d),
                _ => (0.0, p.depth_m * 0.5, w, d + p.depth_m),
            },
            _ => (0.0, 0.0, w, d),
        }
    }

    fn roof_blocks(&self) -> Vec<Part> {
        let (cx, cz, sw, sd) = self.roof_span();
        placed(Self::roof_parts(&self.roof, sw, sd), [cx, self.dimensions.height_m, cz], 0.0)
    }

    /// A roof over a space `sw` wide and `sd` deep, its eaves at height 0.
    pub fn roof_parts(roof: &RoofSpec, sw: f32, sd: f32) -> Vec<Part> {
        let o = roof.overhang_m;
        let (fw, fd) = (sw + 2.0 * o, sd + 2.0 * o);
        let turned = roof.ridge_along_width;
        // As if the ridge ran front to back.
        let (w, d) = if turned { (fd, fw) } else { (fw, fd) };
        let tan = roof.pitch_deg.clamp(3.0, 75.0).to_radians().tan();
        let (c, m) = (roof.cladding.rgb(), roof.cladding.material());
        let dark = c.map(|x| x.saturating_sub(26));
        let p = |s: Shape, y: f32, w: f32, h: f32, d: f32| pt(s, [0.0, y, 0.0], [w, h, d], c, m);
        let mut v: Vec<Part> = Vec::new();
        match roof.active_style {
            RoofStyle::FlatDeck { walkable, parapet } => {
                v.push(p(Shape::Box, 0.0, w, 0.08, d));
                if walkable {
                    v.push(bx(0.0, 0.08, 0.0, w - 0.06, 0.012, d - 0.06, TIMBER));
                }
                if parapet {
                    for s in [-1.0, 1.0] {
                        v.push(pt(Shape::Box, [s * (w * 0.5 - 0.04), 0.08, 0.0], [0.08, 0.35, d], c, m));
                        v.push(pt(Shape::Box, [0.0, 0.08, s * (d * 0.5 - 0.04)], [w, 0.35, 0.08], c, m));
                    }
                }
            }
            RoofStyle::SingleSlopeSkillion => {
                let rise = d * tan;
                v.push(p(Shape::Slant(0.07 / (rise + 0.07)), 0.0, w, rise + 0.07, d));
                // The wall under it.
                let mut k = p(Shape::Ramp, 0.0, w - 2.0 * o, (d - o) * tan, d - 2.0 * o);
                (k.color, k.material) = (None, None);
                v.push(k);
            }
            RoofStyle::GablePitched => {
                let rise = w * 0.5 * tan;
                let t = 0.07;
                v.push(p(Shape::GableShell((1.0 - t / rise.max(0.1)).clamp(0.5, 0.97)), 0.0, w, rise, d));
                let iw = w - 2.0 * o;
                let mut k = p(Shape::Gable, 0.0, iw, (iw * 0.5 * tan - t).max(0.02), d - 2.0 * o);
                (k.color, k.material) = (None, None);
                v.push(k);
            }
            RoofStyle::HipOrPyramid => {
                let (a, b, r) = if d >= w { (w, d, 0.0) } else { (d, w, 90.0) };
                v.push(p(Shape::Box, 0.0, w, 0.05, d));
                v.push(Part { rot: r, ..p(Shape::Hip(1.0 - a / b), 0.05, a, a * 0.5 * tan, b) });
            }
            RoofStyle::GambrelBarn => {
                let low = (w * 0.2 * tan * 1.6).max(0.1);
                let top = (w * 0.3 * tan * 0.5).max(0.05);
                v.push(p(Shape::Bevel(0.6, 1.0), 0.0, w, low, d));
                v.push(p(Shape::Gable, low, w * 0.6, top, d));
            }
            RoofStyle::Mansard => {
                let rise = (w.min(d) * 0.2 * tan).clamp(0.2, 2.5);
                let k = |x: f32| (1.0 - 2.0 * (w.min(d) * 0.1) / x).max(0.3);
                v.push(p(Shape::Bevel(k(w), k(d)), 0.0, w, rise, d));
                v.push(bx(0.0, rise, 0.0, w * k(w) + 0.06, 0.06, d * k(d) + 0.06, TRIM));
                v.push(p(Shape::Bevel(0.5, 0.5), rise + 0.06, w * k(w), w.min(d) * 0.08, d * k(d)));
            }
            RoofStyle::ArchedBarrelVault => {
                let rise = (w * 0.5 * tan).min(w * 0.6).max(0.1);
                v.push(p(Shape::Vault(0.0), 0.0, w, rise, d));
            }
            RoofStyle::CurvedPagoda => {
                // Flat at the eaves and steep at the top, twice over.
                let rise = (w.min(d) * 0.5 * tan).max(0.3);
                let tier = |v: &mut Vec<Part>, y: f32, k: f32, rise: f32| {
                    let steps = [(1.0f32, 0.1f32), (0.76, 0.14), (0.56, 0.2), (0.4, 0.26), (0.26, 0.3)];
                    let mut y = y;
                    for (i, (s, f)) in steps.iter().enumerate() {
                        let next = steps.get(i + 1).map(|n| n.0).unwrap_or(0.1);
                        v.push(p(Shape::Bevel(next / s, next / s), y, w * k * s, rise * f, d * k * s));
                        y += rise * f;
                    }
                };
                tier(&mut v, 0.0, 1.0, rise);
                v.push(bx(0.0, rise * 0.3, 0.0, w * 0.46, rise * 0.45, d * 0.46, dark));
                tier(&mut v, rise * 0.72, 0.64, rise * 0.8);
                v.push(pt(Shape::Cylinder, [0.0, rise * 1.5, 0.0], [0.04, 0.25, 0.04], BRASS, Material::Metal));
            }
            RoofStyle::OpenTrussPergola => {
                for s in [-1.0, 1.0] {
                    v.push(pt(Shape::Box, [s * (w * 0.5 - o - 0.04).max(0.1), 0.0, 0.0], [0.08, 0.14, d], c, m));
                }
                let n = ((d / 0.4).round() as usize).clamp(2, 30);
                for i in 0..n {
                    let z = (i as f32 / (n - 1) as f32 - 0.5) * (d - 0.06);
                    v.push(pt(Shape::Box, [0.0, 0.14, z], [w, 0.12, 0.06], c, m));
                }
            }
        }
        // Its pattern and shine.
        for q in v.iter_mut().filter(|q| q.color == Some(c)) {
            roof.cladding.paint(q);
        }
        placed(v, [0.0; 3], if turned { 90.0 } else { 0.0 })
    }

    /// The chassis, wheels and brakes.
    fn wheels(&self) -> Vec<Part> {
        let Some(c) = self.caster_base.as_ref().filter(|c| c.enabled) else { return Vec::new() };
        let (r, up) = (c.wheel_radius_m, self.lift());
        // Under the porch too.
        let Dimensions3D { width_m: w, depth_m: d, .. } = self.dimensions;
        let (mut cx, mut cz, mut fw, mut fd) = (0.0, 0.0, w, d);
        if let Some(p) = &self.porch {
            let pd = p.depth_m;
            match p.side {
                CardinalSide::Back => (cz, fd) = (-pd * 0.5, d + pd),
                CardinalSide::Left => (cx, fw) = (-pd * 0.5, w + pd),
                CardinalSide::Right => (cx, fw) = (pd * 0.5, w + pd),
                _ => (cz, fd) = (pd * 0.5, d + pd),
            }
        }
        let mut v = vec![bx(cx, up - 0.06, cz, fw, 0.06, fd, DARK)];
        // Half the wheels along the front, half along the back.
        let front = c.wheel_count.div_ceil(2) as usize;
        let lock = if c.brakes_locked { [200, 50, 44] } else { [70, 160, 80] };
        for (n, s) in [(front, 1.0f32), (c.wheel_count as usize - front, -1.0)] {
            for i in 0..n {
                let x = cx + if n < 2 { 0.0 } else { (i as f32 / (n - 1) as f32 - 0.5) * (fw - 3.0 * r).max(0.1) };
                let z = cz + s * (fd * 0.5 - 1.6 * r).max(0.02);
                v.push(pt(Shape::Roll, [x, 0.0, z], [r * 0.7, r * 2.0, r * 2.0], [56, 56, 60], Material::Metal));
                v.push(pt(Shape::Box, [x, r, z], [r * 1.1, up - 0.06 - r, r * 0.8], [140, 142, 150], Material::Metal));
                v.push(pt(Shape::Box, [x, r * 1.1, z + s * r], [r * 0.8, r * 0.4, r * 0.8], lock, Material::Metal));
            }
        }
        v
    }

    /// Its blocks (nothing lit by the plot) and the middle of everything they cover.
    pub fn made(&self) -> (Vec<Part>, [f32; 3]) {
        let v = self.blocks(&|_| None);
        let (lo, hi) = parts_bounds(&v);
        (v, [(lo[0] + hi[0]) * 0.5, lo[1], (lo[2] + hi[2]) * 0.5])
    }

    pub fn item(&self) -> LibItem {
        LibItem { name: self.name.clone(), category: "Custom".into(), material: Material::PaintedWood, color: [206, 194, 166], parts: self.made().0, template: None, recipe: None, assembly: None, structure: Some(Box::new(self.clone())), roof: None, practical: None, mirror: [false; 3] }
    }
}

/// A glazed frame, its foot at the origin.
fn sash(x: f32, w: f32, h: f32, z: f32, c: [u8; 3]) -> Vec<Part> {
    let t = 0.04;
    let mut v = vec![pt(Shape::Box, [x, 0.0, z], [w, h, 0.012], [170, 205, 225], Material::Glass)];
    for s in [-1.0, 1.0] {
        v.push(bx(x + s * (w - t) * 0.5, 0.0, z, t, h, 0.03, c));
    }
    for y in [0.0, (h - t) * 0.5, h - t] {
        v.push(bx(x, y, z, w, t, 0.03, c));
    }
    v
}

fn column(style: ColumnStyle, w: f32, h: f32, c: [u8; 3], m: Material) -> Vec<Part> {
    let b = (w * 0.9).min(h * 0.15);
    let p = |s: Shape, y: f32, w: f32, h: f32| pt(s, [0.0, y, 0.0], [w, h, w], c, m);
    let mut v = vec![p(Shape::Box, 0.0, w, b), p(Shape::Box, h - b, w, b)];
    match style {
        ColumnStyle::SquarePost => v.push(p(Shape::Box, b, w * 0.75, h - 2.0 * b)),
        ColumnStyle::TurnedBaluster => {
            let s = h - 2.0 * b;
            for (y, hh, r, k) in [(0.0, 0.12, 0.9, 0.6), (0.12, 0.3, 0.55, 1.5), (0.42, 0.46, 0.82, 0.6), (0.88, 0.12, 0.5, 1.7)] {
                v.push(p(Shape::Taper(k), b + s * y, w * r, s * hh));
            }
        }
        ColumnStyle::ClassicalFluted => {
            v.push(p(Shape::Cylinder, b, w * 0.8, h - 2.0 * b));
            for i in 0..10 {
                let (s, co) = (i as f32 * 0.6283).sin_cos();
                v.push(pt(Shape::Cylinder, [s * w * 0.39, b * 1.3, co * w * 0.39], [w * 0.09, h - 2.6 * b, w * 0.09], c.map(|x| x.saturating_sub(50)), m));
            }
        }
    }
    v
}

// ------------------------------------------------------------------ on the stage

/// The roof put on a piece, as a piece of its own standing at the same spot.
pub fn roof_piece(p: &Piece) -> Option<Piece> {
    let r = p.roof.as_ref().filter(|_| p.structure.is_none())?;
    let parts = placed(StageObject::roof_parts(r, p.size[0], p.size[2]), [0.0, p.size[1], 0.0], 0.0);
    Some(Piece { parts, base_size: [1.0; 3], size: [1.0; 3], roof: None, pattern: Default::default(), ..p.clone() })
}

impl StageObject {
    /// Any set piece, described as a stage object: its size, place, joints, finish and roof.
    pub fn of_piece(p: &Piece) -> StageObject {
        if let Some(s) = p.structure.as_deref() {
            return s.clone();
        }
        let kind = match p.category.as_str() {
            "Furniture" => ObjectKind::Furniture,
            "Set dressing" => ObjectKind::SetDressing,
            "Hand & practical props" => ObjectKind::HandAndPractical,
            _ => ObjectKind::Scenery,
        };
        let mut joints: Vec<ArticulatedJoint> = Vec::new();
        for q in &p.parts {
            let Some(h) = &q.hinge else { continue };
            if joints.iter().any(|j| j.label == h.label) {
                continue;
            }
            let v = |x, y, z| Vec3 { x, y, z };
            let (motion, now, open) = if h.slide > 0.0 {
                (JointMotion::LinearSlide { axis: v(0.0, 0.0, 1.0), min_travel_m: 0.0, max_travel_m: h.slide }, h.slide * h.open_deg / h.max_deg.max(1.0), h.slide)
            } else {
                let e = h.pivot.unwrap_or([h.side as f32 * q.size[0] * 0.5, 0.0, if h.side == 0 { -q.size[2] * 0.5 } else { 0.0 }]);
                let axis = if h.side == 0 { v(1.0, 0.0, 0.0) } else { v(0.0, if h.outwards { h.side as f32 } else { -(h.side as f32) }, 0.0) };
                (JointMotion::Hinge { pivot_local_m: v(q.offset[0] + e[0], q.offset[1] + e[1], q.offset[2] + e[2]), axis, min_deg: 0.0, max_deg: h.max_deg }, h.open_deg, h.max_deg.min(90.0))
            };
            joints.push(ArticulatedJoint { id: format!("joint-{}", joints.len() + 1), label: h.label.clone(), motion, current_value: now, closed_value: 0.0, open_value: open });
        }
        let mut finish = SurfaceStyle::new(p.material, p.color);
        finish.texture_pattern = p.pattern;
        let plain = RoofSpec { active_style: RoofStyle::GablePitched, pitch_deg: 38.0, overhang_m: 0.1, ridge_along_width: false, cladding: SurfaceStyle::new(Material::PaintedWood, [122, 62, 50]), suggested_styles: Vec::new() };
        let mut s = StageObject {
            id: format!("piece-{}", p.id),
            name: p.name.clone(),
            kind,
            dimensions: Dimensions3D { width_m: p.size[0], height_m: p.size[1], depth_m: p.size[2] },
            transform: StageTransform { position_m: Vec3 { x: p.pos[0], y: p.pos[1], z: p.pos[2] }, rotation_deg: Vec3 { x: 0.0, y: p.rot, z: 0.0 }, scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 } },
            caster_base: None,
            porch: None,
            walls: Vec::new(),
            surfaces: SurfaceMap { default: Some(finish), sides: Vec::new() },
            parts: Vec::new(),
            joints,
            roof: p.roof.clone().unwrap_or(plain),
        };
        s.roof.suggested_styles = s.suggest_roofs();
        s
    }
}

/// The middle of its body on the stage (opening a door or adding a porch doesn't move it).
pub fn root_of(p: &Piece) -> Vec3 {
    let c = p.structure.as_ref().map(|s| s.made().1).unwrap_or_default();
    let o = v3(c[0], 0.0, c[2]).rot_y(p.rot);
    Vec3 { x: p.pos[0] - o.x, y: p.pos[1], z: p.pos[2] - o.z }
}

/// Change a placed structure: its blocks are made again and its body stays where it is.
pub fn change(p: &mut Piece, mut s: StageObject) {
    let at = if p.structure.is_some() { root_of(p) } else { Vec3 { x: p.pos[0], y: p.pos[1], z: p.pos[2] } };
    s.refresh();
    stand(p, s, at, p.rot);
}

/// Stand a structure with the middle of its body at `at`.
pub fn stand(p: &mut Piece, mut s: StageObject, at: Vec3, rot: f32) {
    let at = held(&s, at);
    let (mut parts, c) = s.made();
    for q in &mut parts {
        for i in 0..3 {
            q.offset[i] -= c[i];
        }
    }
    let (lo, hi) = parts_bounds(&parts);
    p.base_size = [0, 1, 2].map(|i| hi[i] - lo[i]);
    p.size = p.base_size;
    p.parts = parts;
    let o = v3(c[0], 0.0, c[2]).rot_y(rot);
    p.pos = [at.x + o.x, at.y, at.z + o.z];
    p.rot = rot;
    if s.caster_base.as_ref().map(|c| c.enabled).unwrap_or(false) {
        p.locked = s.brakes_on();
    }
    s.transform.position_m = at;
    s.transform.rotation_deg.y = rot;
    s.name = p.name.clone();
    p.structure = Some(Box::new(s));
}

/// Keep to its track, if it runs on one.
pub fn held(s: &StageObject, at: Vec3) -> Vec3 {
    match s.caster_base.as_ref().filter(|c| c.enabled).and_then(|c| c.travel_bounds) {
        Some(b) => Vec3 { x: at.x.max(b.min_x_m).min(b.max_x_m), y: at.y, z: at.z.max(b.min_z_m).min(b.max_z_m) },
        None => at,
    }
}

/// Pieces that have been dragged: keep them on their track and their saved place up to date.
pub fn follow(st: &mut StageState) {
    for p in st.pieces.iter_mut() {
        let Some(s) = p.structure.as_ref() else { continue };
        let at = root_of(p);
        let to = held(s, at);
        let rot = p.rot;
        // Too small a difference to be a move.
        let far = |a: Vec3, b: Vec3| (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs() > 1e-4;
        if far(to, at) {
            p.pos[0] += to.x - at.x;
            p.pos[2] += to.z - at.z;
        }
        if let Some(s) = p.structure.as_mut() {
            if far(s.transform.position_m, to) {
                s.transform.position_m = to;
            }
            s.transform.rotation_deg.y = rot;
        }
    }
}
