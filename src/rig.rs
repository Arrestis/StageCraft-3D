// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The venue's own rigging that you add: FOH and LX bars, truss, booms, floor stands,
//! truss towers, motorised winches and masking. Fixtures clamp onto bars, booms and towers.

use crate::math::*;
use crate::mesh::*;
use crate::model::*;
use crate::raster::Geo;
use crate::scene::{fmt_len, Label};
use egui::Color32;

pub const OBJ_RIG: u32 = 8 << 24;

/// A new piece of rigging of the given kind, placed somewhere sensible for this venue.
pub fn new_item(kind: RigKind, v: &Venue, id: u32, existing: &[RigItem]) -> RigItem {
    let n = existing.iter().filter(|r| r.kind == kind).count();
    let pw = v.pros_width * 0.5;
    let d = v.stage_depth;
    let trim = (v.max_trim() - 0.5).clamp(3.0, 9.0).min(v.pros_height + 1.5);
    let side = if n % 2 == 0 { 1.0 } else { -1.0 };
    let (pos, length, drop, color) = match kind {
        RigKind::FohBar => ([0.0, v.pros_height + 0.8, v.house_start_z() + 2.0 + n as f32 * 2.0], v.pros_width + 2.0, 0.0, [60, 60, 66]),
        RigKind::LxBar => ([0.0, trim, -1.5 - n as f32 * 1.5], v.pros_width + 1.0, 0.0, [60, 60, 66]),
        RigKind::Truss => ([0.0, trim, -d * 0.5], v.pros_width.min(8.0), 0.0, [190, 190, 196]),
        RigKind::SideBoom => ([side * (pw + 0.8), 0.0, -1.0 - (n / 2) as f32 * 2.0], 3.0, 0.0, [60, 60, 66]),
        RigKind::Ladder => ([side * (pw + 1.0), 2.2, -1.6 - (n / 2) as f32 * 2.0], 2.4, 0.0, [60, 60, 66]),
        RigKind::SpeakerStand => ([side * (pw + 1.0), 0.0, 0.6], 1.6, 0.0, [40, 40, 44]),
        RigKind::FloorStand => ([side * (pw - 0.5), 0.0, 1.0], 2.0, 0.0, [60, 60, 66]),
        RigKind::TrussTower => ([side * (pw + 0.6), 0.0, -d * 0.6], 4.0, 0.0, [190, 190, 196]),
        RigKind::Winch => ([side * 2.0, if v.has_fly_tower() { v.grid_height } else { v.tower_height() - 0.3 }, -d * 0.5], 0.5, 1.5, [210, 120, 40]),
        RigKind::MaskingLeg => ([side * (pw + 0.2), 0.0, -2.0 - (n / 2) as f32 * 2.0], 1.8, v.pros_height + 0.6, [24, 24, 28]),
        RigKind::MaskingBorder => ([0.0, v.pros_height + 1.0, -2.0 - n as f32 * 2.0], v.pros_width + 2.0, 1.5, [24, 24, 28]),
    };
    let rot = if kind == RigKind::MaskingLeg { 0.0 } else { 0.0 };
    RigItem {
        id,
        name: format!("{} {}", kind.label().split(" (").next().unwrap_or("Rig"), n + 1),
        kind,
        pos,
        rot,
        length,
        drop,
        color,
        visible: true,
        carries: None,
    }
}

/// Motorised winches carry their bar or truss: its trim follows the winch's cable length.
pub fn apply(rig: &mut [RigItem]) {
    let links: Vec<(u32, f32)> = rig
        .iter()
        .filter(|w| w.kind == RigKind::Winch)
        .filter_map(|w| w.carries.map(|c| (c, w.pos[1] - w.drop)))
        .collect();
    for (id, y) in links {
        if let Some(b) = rig.iter_mut().find(|r| r.id == id) {
            b.pos[1] = y.max(0.3);
        }
    }
}

/// The winch carrying this item, if any.
pub fn carried_by(rig: &[RigItem], id: u32) -> Option<usize> {
    rig.iter().position(|w| w.kind == RigKind::Winch && w.carries == Some(id))
}

/// Where a fixture clamped to rig item `id` at `along` sits (None if the item is gone).
pub fn mount_point(rig: &[RigItem], id: u32, along: f32) -> Option<V3> {
    rig.iter().find(|r| r.id == id).map(|r| V3::from_arr(r.point_along(along)))
}

/// Draw the rigging.
pub fn draw(g: &mut Geo, labels: &mut Vec<Label>, rig: &[RigItem], v: &Venue, selected: u32, show_labels: bool, plan_view: bool, feet: bool) {
    let steel = g.mat([62, 62, 68], 0.4, 0);
    let alu = g.mat([196, 198, 204], 0.55, 0);
    for (i, r) in rig.iter().enumerate() {
        if !r.visible {
            continue;
        }
        let obj = OBJ_RIG + i as u32;
        let p = V3::from_arr(r.pos);
        let rot = r.rot;
        let xf_box = |c: V3, w: f32, h: f32, d: f32| move |u: V3| c + v3(u.x * w, u.y * h, u.z * d).rot_y(rot);
        match r.kind {
            RigKind::FohBar | RigKind::LxBar => {
                let a = V3::from_arr(r.point_along(-r.length * 0.5)) + v3(0.0, 0.3, 0.0);
                let b = V3::from_arr(r.point_along(r.length * 0.5)) + v3(0.0, 0.3, 0.0);
                tube(g, a, b, 0.03, 8, steel, obj, None);
                if !plan_view {
                    // Suspension lines up to the grid / ceiling.
                    let top = v.tower_height().max(p.y + 1.0);
                    for e in [a, b] {
                        g.line(e, v3(e.x, top, e.z), [140, 140, 150, 180]);
                    }
                }
            }
            RigKind::Truss => {
                // 300 mm box truss: four chords and diagonal lacing.
                let hs = 0.15;
                let ax = v3(1.0, 0.0, 0.0).rot_y(rot);
                let side = v3(0.0, 0.0, 1.0).rot_y(rot);
                let a = p - ax * (r.length * 0.5);
                let b = p + ax * (r.length * 0.5);
                let corners = [v3(0.0, hs, 0.0) + side * hs, v3(0.0, hs, 0.0) - side * hs, v3(0.0, -hs, 0.0) + side * hs, v3(0.0, -hs, 0.0) - side * hs];
                for c in corners {
                    tube(g, a + c, b + c, 0.025, 6, alu, obj, None);
                }
                let bays = (r.length / 0.5).round().max(1.0) as usize;
                for k in 0..bays {
                    let t0 = k as f32 / bays as f32;
                    let t1 = (k + 1) as f32 / bays as f32;
                    let q0 = a + (b - a) * t0;
                    let q1 = a + (b - a) * t1;
                    for (c0, c1) in [(corners[0], corners[2]), (corners[1], corners[3]), (corners[0], corners[1]), (corners[2], corners[3])] {
                        g.line(q0 + c0, q1 + c1, [200, 202, 210, 255]);
                    }
                }
                if !plan_view && carried_by(rig, r.id).is_none() {
                    let top = v.tower_height().max(p.y + 1.0);
                    for e in [a, b] {
                        g.line(e + v3(0.0, hs, 0.0), v3(e.x, top, e.z), [140, 140, 150, 180]);
                    }
                }
            }
            RigKind::SideBoom => {
                let base = v3(p.x, v.deck_y(p.z) + p.y, p.z);
                world_box(g, base + v3(-0.25, 0.0, -0.25), base + v3(0.25, 0.04, 0.25), steel, obj);
                tube(g, base, base + v3(0.0, r.length, 0.0), 0.025, 8, steel, obj, None);
                // Side arms every 600 mm.
                let mut y = 0.6;
                while y < r.length - 0.1 {
                    let arm = v3(0.25, 0.0, 0.0).rot_y(rot);
                    tube(g, base + v3(0.0, y, 0.0), base + v3(0.0, y, 0.0) + arm, 0.015, 6, steel, obj, None);
                    y += 0.6;
                }
            }
            RigKind::Ladder => {
                let base = v3(p.x, v.deck_y(p.z) + p.y, p.z);
                let w = v3(0.0, 0.0, 0.45).rot_y(rot);
                for e in [-1.0f32, 1.0] {
                    tube(g, base + w * e, base + w * e + v3(0.0, r.length, 0.0), 0.025, 8, steel, obj, None);
                    if !plan_view {
                        let up = base + w * e + v3(0.0, r.length, 0.0);
                        g.line(up, v3(up.x, v.tower_height().max(up.y + 0.5), up.z), [140, 140, 150, 180]);
                    }
                }
                let n = (r.length / 0.6).round().max(1.0) as usize;
                for k in 0..=n {
                    let y = v3(0.0, r.length * k as f32 / n as f32, 0.0);
                    tube(g, base - w + y, base + w + y, 0.022, 6, steel, obj, None);
                }
            }
            RigKind::FloorStand | RigKind::SpeakerStand => {
                let base = v3(p.x, v.deck_y(p.z) + p.y, p.z);
                let top = base + v3(0.0, r.length, 0.0);
                for k in 0..3 {
                    let a = (k as f32 * 120.0 + rot).to_radians();
                    let foot = base + v3(a.cos() * 0.55, 0.0, a.sin() * 0.55);
                    tube(g, foot, base + v3(0.0, 0.55, 0.0), 0.015, 5, steel, obj, None);
                }
                tube(g, base + v3(0.0, 0.5, 0.0), top, 0.022, 8, steel, obj, None);
            }
            RigKind::TrussTower => {
                let base = v3(p.x, v.deck_y(p.z) + p.y, p.z);
                let bp = g.mat([40, 40, 44], 0.3, 0);
                add_shape(g, Shape::Box, &xf_box(base, 0.8, 0.03, 0.8), bp, obj);
                let hs = 0.15;
                let cs = [v3(hs, 0.0, hs).rot_y(rot), v3(-hs, 0.0, hs).rot_y(rot), v3(-hs, 0.0, -hs).rot_y(rot), v3(hs, 0.0, -hs).rot_y(rot)];
                for c in cs {
                    tube(g, base + c, base + c + v3(0.0, r.length, 0.0), 0.025, 6, alu, obj, None);
                }
                let bays = (r.length / 0.5).round().max(1.0) as usize;
                for k in 0..bays {
                    let y0 = r.length * k as f32 / bays as f32;
                    let y1 = r.length * (k + 1) as f32 / bays as f32;
                    for j in 0..4 {
                        g.line(base + cs[j] + v3(0.0, y0, 0.0), base + cs[(j + 1) % 4] + v3(0.0, y1, 0.0), [200, 202, 210, 255]);
                    }
                }
            }
            RigKind::Winch => {
                let body = g.mat(r.color, 0.35, 0);
                add_shape(g, Shape::Box, &xf_box(p - v3(0.0, 0.45, 0.0), 0.5, 0.4, 0.35), body, obj);
                let drum = g.mat([40, 40, 44], 0.5, 0);
                tube(g, p - v3(0.0, 0.45, 0.0) + v3(-0.2, 0.0, 0.0).rot_y(rot), p - v3(0.0, 0.45, 0.0) + v3(0.2, 0.0, 0.0).rot_y(rot), 0.08, 10, drum, obj, None);
                let hook = p - v3(0.0, 0.45 + r.drop, 0.0);
                g.line(p - v3(0.0, 0.45, 0.0), hook, [230, 230, 235, 255]);
                world_box(g, hook - v3(0.04, 0.12, 0.04), hook + v3(0.04, 0.0, 0.04), drum, obj);
                if let Some(c) = r.carries.and_then(|id| rig.iter().find(|x| x.id == id)) {
                    let to = V3::from_arr([c.pos[0], c.pos[1], c.pos[2]]);
                    g.line(hook, to, [255, 170, 60, 230]);
                }
            }
            RigKind::MaskingLeg | RigKind::MaskingBorder => {
                let m = g.mat(r.color, 0.02, 0);
                let (c, h) = if r.kind == RigKind::MaskingLeg { (v3(p.x, v.deck_y(p.z) + p.y, p.z), r.drop) } else { (p - v3(0.0, r.drop, 0.0), r.drop) };
                // A few pleats so it reads as fabric.
                let n = ((r.length / 0.4).round() as usize).max(2);
                for k in 0..n {
                    let x0 = -r.length * 0.5 + r.length * k as f32 / n as f32;
                    let x1 = -r.length * 0.5 + r.length * (k + 1) as f32 / n as f32;
                    let zf = if k % 2 == 0 { 0.04 } else { -0.04 };
                    let q = |x: f32, y: f32, z: f32| c + v3(x, y, z).rot_y(rot);
                    g.quad(q(x0, 0.0, -zf), q(x1, 0.0, zf), q(x1, h, zf), q(x0, h, -zf), m, obj);
                }
                if r.kind == RigKind::MaskingBorder && !plan_view {
                    let a = c + v3(-r.length * 0.5, h, 0.0).rot_y(rot);
                    let b = c + v3(r.length * 0.5, h, 0.0).rot_y(rot);
                    tube(g, a, b, 0.024, 6, steel, obj, None);
                }
            }
        }
        if show_labels && selected == obj {
            let what = match r.kind {
                k if k.is_bar() || k == RigKind::MaskingBorder => format!("{} · trim {}", r.name, fmt_len(r.pos[1], feet)),
                RigKind::Winch => format!("{} · cable {}", r.name, fmt_len(r.drop, feet)),
                _ => format!("{} · {}", r.name, fmt_len(r.length, feet)),
            };
            let at = if r.kind.is_upright() { p + v3(0.0, r.length + 0.3, 0.0) } else { p + v3(0.0, 0.35, 0.0) };
            labels.push(Label { pos: at, text: what, color: Color32::from_rgb(255, 170, 60) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_winch_carries_its_truss() {
        let v = crate::venues::presets().into_iter().next().unwrap();
        let mut rig = vec![new_item(RigKind::Truss, &v, 1, &[]), new_item(RigKind::Winch, &v, 2, &[])];
        rig[1].pos[1] = 8.0;
        rig[1].drop = 2.5;
        rig[1].carries = Some(1);
        apply(&mut rig);
        assert!((rig[0].pos[1] - 5.5).abs() < 1e-4);
        assert_eq!(carried_by(&rig, 1), Some(1));
    }

    #[test]
    fn fixtures_spread_across_a_turned_bar() {
        let mut bar = new_item(RigKind::LxBar, &crate::venues::presets()[0], 1, &[]);
        bar.pos = [0.0, 6.0, -2.0];
        bar.rot = 90.0;
        bar.length = 4.0;
        let p = bar.point_along(1.0);
        assert!((p[0]).abs() < 1e-4 && (p[2] + 3.0).abs() < 1e-4 && (p[1] - 5.7).abs() < 1e-4);
        // Clamped to the end of the bar.
        let e = bar.point_along(9.0);
        assert!((e[2] + 4.0).abs() < 1e-4);
    }
}
