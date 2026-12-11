// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Swapping a wall of a stage object for another kind, in place.

use crate::compound::*;
use crate::model::Part;

impl WallSlot {
    pub fn label(self) -> &'static str {
        match self {
            WallSlot::SolidFlat => "Solid flat",
            WallSlot::HingedFlats { .. } => "Hinged flats",
            WallSlot::Doorway { .. } => "Door",
            WallSlot::Window { sliding: true, .. } => "Sliding window",
            WallSlot::Window { .. } => "Window",
            WallSlot::ArchOpening { .. } => "Archway",
            WallSlot::OpenSide => "Open (no wall)",
        }
    }
    pub fn same_kind(self, o: WallSlot) -> bool {
        self.label() == o.label()
    }
}

impl StageObject {
    /// What a wall is now.
    pub fn slot(&self, side: CardinalSide) -> WallSlot {
        if let Some(w) = self.walls.iter().find(|w| w.side == side) {
            return w.slot;
        }
        let mut found = WallSlot::SolidFlat;
        for p in self.parts.iter().filter(|p| p.side == Some(side)) {
            let d = p.dimensions;
            match p.kind {
                ScenicPartKind::WallFlat { is_hinged_flat: true } => return WallSlot::HingedFlats { panel_count: self.panels(side).len() as u8, width_m: None, height_m: None, hinge_edge: HingeEdge::Left, max_swing_deg: 170.0 },
                ScenicPartKind::Door { .. } => return WallSlot::Doorway { width_m: d.width_m, height_m: d.height_m },
                ScenicPartKind::Window { sliding } => found = WallSlot::Window { width_m: d.width_m, height_m: d.height_m, sliding },
                _ => {}
            }
        }
        found
    }

    /// What a wall could be, at sizes that suit it.
    pub fn wall_choices(&self, side: CardinalSide) -> Vec<WallSlot> {
        let (len, h) = (self.len(side), self.dimensions.height_m);
        vec![
            WallSlot::SolidFlat,
            WallSlot::HingedFlats { panel_count: 2, width_m: None, height_m: None, hinge_edge: HingeEdge::Both, max_swing_deg: 120.0 },
            WallSlot::Doorway { width_m: 0.8f32.min(len * 0.7), height_m: 1.9f32.min(h * 0.9) },
            WallSlot::Window { width_m: 0.8f32.min(len * 0.6), height_m: h * 0.4, sliding: false },
            WallSlot::Window { width_m: 0.8f32.min(len * 0.6), height_m: h * 0.4, sliding: true },
            WallSlot::ArchOpening { width_m: 1.0f32.min(len * 0.7), height_m: 1.95f32.min(h * 0.9) },
            WallSlot::OpenSide,
        ]
    }

    /// Swap one wall for another kind. Doors, windows and hinged flats that were in it go (with
    /// their joints); everything else stays as it is.
    pub fn swap_wall(&mut self, side: CardinalSide, slot: WallSlot) {
        let keep_open: Vec<f32> = self.panels(side).iter().filter_map(|i| self.parts[*i].joint_id.clone()).filter_map(|id| self.joints.iter().find(|j| j.id == id).map(|j| j.current_value)).collect();
        let gone: Vec<PartId> = self
            .parts
            .iter()
            .filter(|p| p.side == Some(side) && matches!(p.kind, ScenicPartKind::WallFlat { .. } | ScenicPartKind::Door { .. } | ScenicPartKind::Window { .. } | ScenicPartKind::Drawer { .. }))
            .map(|p| p.id.clone())
            .collect();
        for id in gone {
            self.remove_part(&id);
        }
        self.walls.retain(|w| w.side != side);
        let size = |o: &mut StageObject, id: &str, w: f32, h: f32| {
            if let Some(p) = o.parts.iter_mut().find(|p| p.id == id) {
                (p.dimensions.width_m, p.dimensions.height_m) = (w, h);
            }
        };
        match slot {
            WallSlot::SolidFlat => {}
            WallSlot::OpenSide | WallSlot::ArchOpening { .. } => self.walls.push(Wall { side, slot }),
            WallSlot::HingedFlats { panel_count, max_swing_deg, .. } => {
                self.walls.push(Wall { side, slot });
                for k in 0..panel_count.clamp(1, 8) {
                    let id = self.add(NewPart::HingedFlat, side);
                    let finish = self.surfaces.side(side).or(self.surfaces.default.as_ref()).cloned();
                    let Some(p) = self.parts.iter_mut().find(|p| p.id == id) else { continue };
                    p.label = format!("{} flat {}", side.label(), k + 1);
                    if let Some(f) = finish {
                        p.surface = f;
                    }
                    let j = p.joint_id.clone();
                    if let Some(j) = j.and_then(|j| self.joint_mut(&j)) {
                        j.open_value = max_swing_deg.min(90.0);
                        j.current_value = keep_open.get(k as usize).copied().unwrap_or(0.0);
                    }
                }
            }
            WallSlot::Doorway { width_m, height_m } => {
                let id = self.add(NewPart::Door, side);
                size(self, &id, width_m, height_m);
            }
            WallSlot::Window { width_m, height_m, sliding } => {
                let id = self.add(if sliding { NewPart::SlidingWindow } else { NewPart::Window }, side);
                size(self, &id, width_m, height_m);
            }
        }
        self.refresh();
    }

    /// The hinged flats on a side, in order.
    pub fn panels(&self, side: CardinalSide) -> Vec<usize> {
        self.parts.iter().enumerate().filter(|(_, p)| p.side == Some(side) && matches!(p.kind, ScenicPartKind::WallFlat { is_hinged_flat: true })).map(|(i, _)| i).collect()
    }

    /// A hinged flat's width, height, place along its side, whether it hinges on its right
    /// edge, and how far it swings.
    pub fn panel(&self, i: usize) -> Option<(f32, f32, f32, bool, f32)> {
        let p = &self.parts[i];
        let side = p.side.filter(|_| matches!(p.kind, ScenicPartKind::WallFlat { is_hinged_flat: true }))?;
        let all = self.panels(side);
        let (n, k) = (all.len().max(1), all.iter().position(|x| *x == i)?);
        let (len, h) = (self.len(side), self.dimensions.height_m);
        let (w, hh, edge, max) = match self.walls.iter().find(|w| w.side == side).map(|w| w.slot) {
            Some(WallSlot::HingedFlats { width_m, height_m, hinge_edge, max_swing_deg, .. }) => (width_m.unwrap_or(len).clamp(0.2, len.max(0.2)), height_m.unwrap_or(h).clamp(0.2, h.max(0.2)), hinge_edge, max_swing_deg.clamp(10.0, 180.0)),
            _ => (len, h, HingeEdge::Left, 170.0),
        };
        let each = w / n as f32;
        let right = match edge {
            HingeEdge::Left => false,
            HingeEdge::Right => true,
            HingeEdge::Both => k * 2 >= n,
        };
        Some((each, hh, (k as f32 + 0.5) * each - w * 0.5, right, max))
    }

    /// The wall left round hinged flats that don't fill their side.
    pub fn hinged_surrounds(&self) -> Vec<Part> {
        let mut v = Vec::new();
        for w in &self.walls {
            let WallSlot::HingedFlats { width_m, height_m, .. } = w.slot else { continue };
            let (len, h) = (self.len(w.side), self.dimensions.height_m);
            let (ww, hh) = (width_m.unwrap_or(len).clamp(0.2, len.max(0.2)), height_m.unwrap_or(h).clamp(0.2, h.max(0.2)));
            let mut add = |u: f32, y: f32, pw: f32, ph: f32| {
                if pw > 0.02 && ph > 0.02 {
                    let mut p = self.wall_block(w.side, u, y, pw, ph);
                    (p.color, p.material) = (None, None);
                    if let Some(f) = self.surfaces.side(w.side).or(self.surfaces.default.as_ref()) {
                        f.paint(&mut p);
                    }
                    v.push(p);
                }
            };
            let edge = (len - ww) * 0.5;
            add(-(ww + edge) * 0.5, 0.0, edge, h);
            add((ww + edge) * 0.5, 0.0, edge, h);
            add(0.0, hh, ww, h - hh);
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_swap_in_place_and_take_their_joints_with_them() {
        let mut s = StageObject::starter();
        let joints = s.joints.len();
        assert!(matches!(s.slot(CardinalSide::Front), WallSlot::Doorway { .. }));
        s.swap_wall(CardinalSide::Front, WallSlot::HingedFlats { panel_count: 4, width_m: Some(1.6), height_m: Some(1.8), hinge_edge: HingeEdge::Both, max_swing_deg: 100.0 });
        assert_eq!(s.joints.len(), joints - 1 + 4, "the door's joint went, four came");
        let p = s.panels(CardinalSide::Front);
        let d = s.parts[p[0]].dimensions;
        assert!((d.width_m - 0.4).abs() < 1e-3 && (d.height_m - 1.8).abs() < 1e-3);
        let (a, b) = (s.panel(p[0]).unwrap(), s.panel(p[3]).unwrap());
        assert!(!a.3 && b.3 && a.4 == 100.0, "hinged from both ends");
        assert!(s.parts.iter().any(|p| matches!(p.kind, ScenicPartKind::PracticalLight { .. })), "the wall light stays");
        s.toggle_open();
        // Every other wall, every other kind.
        for side in CardinalSide::WALLS {
            for k in s.wall_choices(side) {
                s.swap_wall(side, k);
                assert!(s.slot(side).same_kind(k), "{} {}", side.label(), k.label());
                let used: Vec<&String> = s.parts.iter().filter_map(|p| p.joint_id.as_ref()).collect();
                assert_eq!(used.len(), s.joints.len(), "no joints left over");
                assert!(s.made().0.iter().all(|q| q.size.iter().all(|x| x.is_finite() && *x > 0.0)));
            }
        }
        let back: StageObject = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn each_side_can_have_its_own_finish() {
        use crate::model::*;
        let mut s = StageObject::starter();
        let mut f = SurfaceStyle::new(Material::Stone, [158, 80, 62]);
        f.texture_pattern = TexturePattern::Brick;
        s.surfaces.set_side(CardinalSide::Back, Some(f));
        let parts = s.made().0;
        let bricks: Vec<&Part> = parts.iter().filter(|p| p.pattern == TexturePattern::Brick).collect();
        assert!(!bricks.is_empty() && bricks.iter().all(|p| p.rot.round() as i32 == 180), "only the back");
    }
}
