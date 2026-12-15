// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Set dressing: wallpaper on flats and boxes (a thin papered skin on the chosen face, which
//! swings with a hinged flat), and greenery: potted plants either side of the way in, window
//! boxes, ivy along the top edge and ferns along the foot.

use crate::build::*;
use crate::kinds::Base;
use crate::recipe::*;

/// Dress the blocks of one part.
pub(crate) fn dress(v: &mut Vec<Block>, u: &Unit) {
    let d = &u.dressing;
    if d.is_bare() || v.is_empty() {
        return;
    }
    let (lo, hi) = bounds(v);
    if d.paper != Paper::None {
        let paint = Paint { paper: d.paper, color: d.color, accent: d.accent, scale: d.scale };
        match u.base {
            Base::Box if u.is_shell() => {
                let (inside, outside) = d.side.faces(true);
                skins(v, u.wall_t, inside, outside, paint);
            }
            Base::Box => {
                let (_, outside) = d.side.faces(true);
                if outside || d.side == PaperSide::Usual {
                    solid_skins(v, u, paint);
                }
            }
            Base::Wall => {
                let (back, front) = d.side.faces(false);
                skins(v, u.d, back, front, paint);
            }
            _ => {}
        }
    }
    plants(v, u, lo, hi);
}

fn paper_finish(p: Paint) -> Finish {
    let kind = match p.paper {
        Paper::Brick => FinishKind::Brick,
        Paper::Wainscot => FinishKind::Wood,
        Paper::Plaster => FinishKind::Plaster,
        _ => FinishKind::Painted,
    };
    Finish { kind, color: p.color }
}

/// A papered skin on each face of each wall panel `thick` thick: inside (-z) and/or outside
/// (+z). Hinged panels keep their hinge, so the paper swings with them.
fn skins(v: &mut Vec<Block>, thick: f32, inside: bool, outside: bool, paint: Paint) {
    let panels: Vec<Block> = v
        .iter()
        .filter(|b| b.tool == Tool::Box && b.finish.is_none() && (b.size[2] - thick).abs() < 0.002 && b.size[0] > 0.03 && b.size[1] > 0.05)
        .filter(|b| b.swing.as_ref().map(|s| s.side != 0).unwrap_or(true))
        .cloned()
        .collect();
    for b in panels {
        for (on, s) in [(outside, 1.0f32), (inside, -1.0)] {
            if !on {
                continue;
            }
            let off = s * (thick * 0.5 + 0.003);
            let (dx, dz) = turn(0.0, off, b.rot);
            let mut k = blk(Tool::Box, [b.at[0] + dx, b.at[1], b.at[2] + dz], [b.size[0], b.size[1], 0.004]);
            k.rot = b.rot;
            k.finish = Some(paper_finish(paint));
            k.paint = Some(paint);
            if let Some(sw) = &b.swing {
                let p = sw.pivot.unwrap_or([sw.side as f32 * b.size[0] * 0.5, 0.0, 0.0]);
                k.swing = Some(Swing { pivot: Some([p[0], p[1], p[2] - off]), ..sw.clone() });
            }
            v.push(k);
        }
    }
}

/// Paper round the four sides of a solid box.
fn solid_skins(v: &mut Vec<Block>, u: &Unit, paint: Paint) {
    let (w, d, h) = (u.w, u.d, (u.h - u.bevel).max(0.02));
    for (rot, len, out) in [(0.0, w, d), (180.0, w, d), (-90.0f32, d, w), (90.0, d, w)] {
        let (x, z) = turn(0.0, out * 0.5 + 0.003, rot);
        let mut k = blk(Tool::Box, [x, 0.0, z], [len, h, 0.004]);
        k.rot = rot;
        k.finish = Some(paper_finish(paint));
        k.paint = Some(paint);
        v.push(k);
    }
}

fn grown(base: Base, w: f32, d: f32, h: f32, seed: u32) -> Unit {
    let mut u = Unit::new(base);
    (u.w, u.d, u.h, u.seed) = (w, d, h, seed);
    u
}

/// The way in on the front: (middle, width) of a door, doorway or flat doors.
fn way_in(u: &Unit) -> Option<(f32, f32)> {
    u.openings
        .iter()
        .find(|o| o.face == Face::Front && matches!(o.kind, OpeningKind::Door | OpeningKind::Doorway | OpeningKind::Curtain | OpeningKind::FlatDoors))
        .map(|o| (o.x, o.w))
}

/// Make a block swing with a leaf: the same hinge, with the hinge line moved to where the leaf's
/// is, seen from the block.
fn attach(b: &mut Block, leaf: &Block) {
    let Some(sw) = &leaf.swing else { return };
    let p = sw.pivot.unwrap_or([sw.side as f32 * leaf.size[0] * 0.5, 0.0, 0.0]);
    let (dx, dy, dz) = (p[0] + leaf.at[0] - b.at[0], p[1] + leaf.at[1] - b.at[1], p[2] + leaf.at[2] - b.at[2]);
    let (x, z) = turn(dx, dz, -b.rot);
    b.swing = Some(Swing { pivot: Some([x, dy, z]), ..sw.clone() });
}

fn plants(v: &mut Vec<Block>, u: &Unit, lo: [f32; 3], hi: [f32; 3]) {
    let d = &u.dressing;
    if !d.has_plants() {
        return;
    }
    let seed = u.seed.wrapping_add(977);
    let front = hi[2];
    let width = hi[0] - lo[0];
    let top = hi[1];
    let stairs = matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs);
    if d.potted {
        let pot = grown(Base::PottedPlant, 0.45, 0.45, 0.95, seed);
        let one = crate::nature::potted(&pot);
        // Either side of the way in; otherwise either side of the whole thing.
        let xs = match way_in(u) {
            Some((x, ow)) if ow < width * 0.7 => [x - ow * 0.5 - 0.32, x + ow * 0.5 + 0.32],
            _ => [lo[0] - 0.32, hi[0] + 0.32],
        };
        let z = if stairs { front - 0.3 } else { front + 0.3 };
        for x in xs {
            v.extend(moved(&one, x, 0.0, z, 0.0));
        }
    }
    if d.ferns {
        let fern = grown(Base::Fern, 0.6, 0.6, 0.6, seed + 11);
        let gap = way_in(u);
        let n = ((width / 0.9).round() as u32).clamp(2, 8);
        for i in 0..n {
            let x = lo[0] + width * (i as f32 + 0.5) / n as f32;
            if gap.map(|(gx, gw)| (x - gx).abs() < gw * 0.5 + 0.25).unwrap_or(false) {
                continue;
            }
            let mut f = fern.clone();
            f.seed = seed + 31 * i;
            v.extend(moved(&crate::nature::fern(&f), x, 0.0, front + 0.28, 0.0));
        }
    }
    if d.ivy && !stairs {
        // Draped along the top edge, and climbing up one end. On flats that swing, the ivy
        // grows on each leaf and swings with it.
        let leaves: Vec<Block> = v
            .iter()
            .filter(|k| k.tool == Tool::Box && k.finish.is_none() && k.paint.is_none() && k.size[0] > 0.3 && k.size[1] > 0.6 && k.rot.abs() < 0.5)
            .filter(|k| k.swing.as_ref().map(|s| s.side != 0).unwrap_or(false))
            .cloned()
            .collect();
        let drape_on = |v: &mut Vec<Block>, x0: f32, x1: f32, y_top: f32, z: f32, leaf: Option<&Block>, climb: bool, k: u32| {
            let wd = (x1 - x0).max(0.2);
            let drape = grown(Base::HangingFoliage, wd * 0.92, 0.22, (y_top * 0.35).clamp(0.3, 1.0), seed + 5 + k);
            let mut b = crate::nature::hanging(&drape);
            // No pole: it hangs from the top edge.
            b.retain(|q| q.tool != Tool::Roll);
            let mut grown_here = moved(&b, (x0 + x1) * 0.5, y_top - drape.h + 0.05, z, 0.0);
            if climb {
                let c = grown(Base::Vine, (wd * 0.3).clamp(0.4, 1.0), 0.15, y_top * 0.9, seed + 9 + k);
                grown_here.extend(moved(&crate::nature::vine(&c), x0 + c.w * 0.5 + 0.05, 0.0, z + 0.02, 0.0));
            }
            if let Some(l) = leaf {
                for q in grown_here.iter_mut() {
                    attach(q, l);
                }
            }
            v.extend(grown_here);
        };
        if leaves.is_empty() {
            drape_on(v, lo[0], hi[0], top, front + 0.06, None, true, 0);
        } else {
            for (k, l) in leaves.iter().enumerate() {
                let (x0, x1) = (l.at[0] - l.size[0] * 0.5, l.at[0] + l.size[0] * 0.5);
                let face = l.at[2] + l.size[2] * 0.5 + 0.06;
                drape_on(v, x0, x1, l.at[1] + l.size[1], face, Some(l), k == 0, k as u32);
            }
        }
    }
    if d.window_boxes {
        for o in u.openings.iter().filter(|o| o.kind == OpeningKind::Window) {
            let (rot, out) = match o.face {
                Face::Front => (0.0, u.d * 0.5),
                Face::Back => (180.0, u.d * 0.5),
                Face::Left => (-90.0, u.w * 0.5),
                Face::Right => (90.0, u.w * 0.5),
                _ => continue,
            };
            let out = if u.base == Base::Wall { u.d * 0.5 } else { out };
            let trough = grown(Base::Flowers, o.w, 0.22, 0.38, seed + 17);
            let (x, z) = turn(o.x, out + 0.12, rot);
            v.extend(moved(&crate::nature::flowers(&trough), x, (o.sill - 0.17).max(0.0), z, rot));
        }
    }
}
