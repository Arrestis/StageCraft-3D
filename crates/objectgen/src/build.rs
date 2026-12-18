// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From a recipe to building blocks. Each block is something Stagecraft's own modelling tools
//! make: nothing here is a ready-made mesh.

use crate::kinds::{Base, Style};
use crate::recipe::*;
use crate::{cloth, curves, furniture, nature, scenic};

/// A Stagecraft modelling tool. Every block is this shape stretched to its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Box,
    Cylinder,
    Cone,
    Sphere,
    /// Wedge rising towards the back.
    Ramp,
    /// Solid stairs rising towards the back.
    Stairs(u8),
    /// The panel above a rounded arch.
    ArchTop,
    /// Solid triangular prism: the triangles face front and back.
    Gable,
    /// Two roof slopes over a gable. The number is the inside size as a share of the outside.
    GableShell(f32),
    /// Four-sided roof. The number is the ridge length (front to back) as a share of the depth.
    Hip(f32),
    /// Box with a smaller top: the top's width and depth as a share of the bottom's.
    Bevel(f32, f32),
    /// Ring sector: inside radius as a share of the outside, and degrees round.
    Arc(f32, f32),
    /// The curved panel above a rounded arch in a curved wall.
    ArcArch(f32, f32),
    /// Ring sector that climbs as it goes round; the last number is its own thickness.
    Helix(f32, f32, f32),
    /// Half ball (degrees round).
    Dome(f32),
    /// Half barrel lying front to back; its hollow as a share of the whole.
    Vault(f32),
    /// The panel above a pointed arch.
    GothicTop,
    /// Square panel with a round hole.
    RoundHole,
    /// Round post: its top width as a share of its bottom.
    Taper(f32),
    /// Leaning branch, to the right: thinner at the top, thickness as a share of its width.
    Limb(f32, f32),
    /// Round bar lying left to right.
    Roll,
    /// Bar rising to the back: its thickness as a share of its height.
    Slant(f32),
    /// Pleated cloth with this many folds.
    Drape(f32),
    /// Cloth looped up in scallops.
    Swag(u32),
    /// Points of light (how many, pattern).
    Stars(u32, u32),
    /// Ball of leaves (how many, pattern).
    Leaves(u32, u32),
    /// Clipped box of leaves (how many, pattern).
    LeafBox(u32, u32),
    /// Blades or fronds (how many, how far they arch over).
    Blades(u32, f32),
    /// Boulder (pattern).
    Rock(u32),
}

/// How a hinged block swings (see Stagecraft's `Hinge`).
#[derive(Clone, Debug, PartialEq)]
pub struct Swing {
    /// -1 = hinged on its left edge, +1 = right edge, 0 = back edge (a lid).
    pub side: i8,
    pub open_deg: f32,
    pub label: String,
    /// Hinge line from the block's own base centre (None = its edge).
    pub pivot: Option<[f32; 3]>,
    /// Swings towards the block's front (+z) rather than its back.
    pub outwards: bool,
    /// Furthest it opens, in degrees.
    pub max_deg: f32,
}

impl Swing {
    pub fn new(side: i8, open_deg: f32, label: &str, pivot: Option<[f32; 3]>) -> Swing {
        Swing { side, open_deg, label: label.into(), pivot, outwards: true, max_deg: 110.0 }
    }
}

/// Wallpaper or a wall treatment painted on a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub paper: Paper,
    pub color: [u8; 3],
    pub accent: [u8; 3],
    pub scale: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub tool: Tool,
    /// Middle of its base (x, z) and its bottom (y).
    pub at: [f32; 3],
    /// Width, height, depth.
    pub size: [f32; 3],
    /// Turn about the upright axis, degrees.
    pub rot: f32,
    /// None = the object's main finish (its first part's).
    pub finish: Option<Finish>,
    pub swing: Option<Swing>,
    /// 1 = solid; lower is see-through.
    pub opacity: f32,
    /// How much it lights up by itself.
    pub glow: f32,
    /// Wallpaper on it.
    pub paint: Option<Paint>,
}

pub(crate) const TRIM: Finish = Finish { kind: FinishKind::Painted, color: [235, 230, 220] };
pub(crate) const DOOR: Finish = Finish { kind: FinishKind::Timber, color: [120, 70, 40] };
pub(crate) const BRASS: Finish = Finish { kind: FinishKind::Metal, color: [200, 170, 90] };
pub(crate) const IRON: Finish = Finish { kind: FinishKind::Steel, color: [58, 60, 66] };
pub(crate) const DARK_WOOD: Finish = Finish { kind: FinishKind::Timber, color: [92, 60, 38] };

/// Turn a point about the upright axis (the same way Stagecraft turns set pieces).
pub(crate) fn turn(x: f32, z: f32, deg: f32) -> (f32, f32) {
    let (s, c) = deg.to_radians().sin_cos();
    (x * c + z * s, -x * s + z * c)
}

/// A repeatable random number in 0..1.
pub(crate) fn rnd(seed: u32, i: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ i.wrapping_mul(0x85EB_CA77) ^ 0x51ED_270B;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65536.0
}

pub(crate) fn darker(f: Finish, by: u8) -> Finish {
    Finish { kind: f.kind, color: f.color.map(|x| x.saturating_sub(by)) }
}

pub(crate) fn lighter(f: Finish, by: u8) -> Finish {
    Finish { kind: f.kind, color: f.color.map(|x| x.saturating_add(by)) }
}

pub(crate) fn blk(tool: Tool, at: [f32; 3], size: [f32; 3]) -> Block {
    Block { tool, at, size: size.map(|s| s.max(0.003)), rot: 0.0, finish: None, swing: None, opacity: 1.0, glow: 0.0, paint: None }
}

/// Lowest and highest corner of a set of blocks (doors shut).
pub fn bounds(blocks: &[Block]) -> ([f32; 3], [f32; 3]) {
    if blocks.is_empty() {
        return ([0.0; 3], [0.0; 3]);
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for b in blocks {
        let (hw, hd) = (b.size[0] * 0.5, b.size[2] * 0.5);
        let corners: Vec<(f32, f32)> = match b.tool {
            // Curves only reach as far as the curve itself.
            Tool::Arc(inner, sweep) | Tool::ArcArch(inner, sweep) | Tool::Helix(inner, sweep, _) => {
                curves::arc_outline(inner, sweep).into_iter().map(|(x, z)| (x * hw, z * hd)).collect()
            }
            Tool::Cylinder | Tool::Cone | Tool::Sphere => (0..24).map(|i| (i as f32 * 15f32.to_radians()).sin_cos()).map(|(s, c)| (s * hw, c * hd)).collect(),
            _ => vec![(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)],
        };
        for (x, z) in corners {
            let (x, z) = turn(x, z, b.rot);
            lo[0] = lo[0].min(b.at[0] + x);
            hi[0] = hi[0].max(b.at[0] + x);
            lo[2] = lo[2].min(b.at[2] + z);
            hi[2] = hi[2].max(b.at[2] + z);
        }
        lo[1] = lo[1].min(b.at[1]);
        hi[1] = hi[1].max(b.at[1] + b.size[1]);
    }
    (lo, hi)
}

/// Build a recipe. The object's base is on the floor (lowest point y = 0) and its front faces +Z.
pub fn build(r: &Recipe) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let Some(main) = r.units.first() else { return out };
    // The first part, in a row if there are several.
    let one = unit_blocks(main);
    let n = main.count.max(1);
    let step = main.w + main.w.max(0.8);
    for i in 0..n {
        let x = (i as f32 - (n - 1) as f32 * 0.5) * step;
        out.extend(moved(&one, x, 0.0, 0.0, 0.0));
    }
    let main_w = main.w + step * (n - 1) as f32;
    let main_top = bounds(&out).1[1];
    // Curved things reach further up and downstage than they are thick.
    let main_d = if main.arc > 0.5 || main.base.tag() == crate::kinds::Tag::Curved { bounds(&one).1[2] * 2.0 } else { main.d };
    // Extra parts.
    let on_top_total: u32 = r.units.iter().skip(1).filter(|u| u.place == Place::OnTop).map(|u| u.count.max(1)).sum();
    let mut on_top_i = 0u32;
    for u in r.units.iter().skip(1) {
        let mut b = unit_blocks(u);
        if u.hang > 0.0 && main.hang <= 0.0 {
            b = moved(&b, 0.0, u.hang, 0.0, 0.0);
        }
        if u.finish != main.finish {
            for x in b.iter_mut().filter(|x| x.finish.is_none()) {
                x.finish = Some(u.finish);
            }
        }
        let cnt = u.count.max(1);
        // Steps and ramps lead up to the side they are on.
        let leads = u.base.leads();
        let spread = |i: u32| (i as f32 - (cnt - 1) as f32 * 0.5) * (u.w + 0.4);
        match u.place {
            Place::OnTop => {
                for _ in 0..cnt {
                    let x = ((on_top_i as f32 + 0.5) / on_top_total.max(1) as f32 - 0.5) * main_w;
                    on_top_i += 1;
                    // Rails run along the back edge.
                    let z = if u.base == Base::Rail { (u.d - main_d) * 0.5 } else { 0.0 };
                    out.extend(moved(&b, x, main_top, z, 0.0));
                }
            }
            Place::Front | Place::Back => {
                let s = if u.place == Place::Front { 1.0 } else { -1.0 };
                let rot = if leads && s < 0.0 { 180.0 } else { 0.0 };
                // Ivy climbs either side of a way through.
                let sides = u.base == Base::Vine && matches!(main.base, Base::Arch | Base::Frame);
                let cnt = if sides { 2 } else { cnt };
                for i in 0..cnt {
                    let x = if sides { (i as f32 - 0.5) * (main_w - u.w).max(0.0) } else { spread(i) };
                    out.extend(moved(&b, x, 0.0, s * (main_d + u.d) * 0.5, rot));
                }
            }
            Place::Left | Place::Right => {
                let s = if u.place == Place::Left { -1.0 } else { 1.0 };
                for i in 0..cnt {
                    if leads {
                        out.extend(moved(&b, s * (main_w + u.d) * 0.5, 0.0, spread(i), 90.0 * s));
                    } else if u.base == Base::Wall && main.base == Base::Wall {
                        // A return: a side wall coming forward from the end of the main wall.
                        out.extend(moved(&b, s * (main_w - u.d) * 0.5, 0.0, (main_d + u.w) * 0.5, -90.0 * s));
                    } else {
                        let x = s * ((main_w + u.w) * 0.5 + i as f32 * (u.w + 0.2));
                        out.extend(moved(&b, x, 0.0, 0.0, 0.0));
                    }
                }
            }
            Place::Corners => {
                // On the corners of a platform; just outside the corners of anything taller.
                let on = main.base == Base::Platform || main.h <= 1.2;
                let (x, z, y) = if on { ((main_w - u.w) * 0.5, (main_d - u.d) * 0.5, main_top) } else { ((main_w + u.w) * 0.5, (main_d + u.d) * 0.5, 0.0) };
                for (sx, sz) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    out.extend(moved(&b, sx * x, y, sz * z, 0.0));
                }
            }
            Place::Beside => {
                for _ in 0..cnt {
                    let x = bounds(&out).1[0] - bounds(&b).0[0] + 0.3;
                    out.extend(moved(&b, x, 0.0, 0.0, 0.0));
                }
            }
        }
    }
    // Grounded: the lowest point stands on the floor.
    let lo = bounds(&out).0[1];
    for b in out.iter_mut() {
        b.at[1] -= lo;
    }
    if r.mirror[0] {
        mirror_x(&mut out);
    }
    if r.mirror[2] {
        mirror_z(&mut out);
    }
    out
}

/// Mirror blocks left to right (across x = 0). Every block stays a block of its own kind:
/// turns are reversed, hinges change sides, and spiral rails climb the other way round, so
/// nothing ends up inside out.
pub fn mirror_x(v: &mut [Block]) {
    for b in v.iter_mut() {
        b.at[0] = -b.at[0];
        b.rot = -b.rot;
        match b.tool {
            Tool::Helix(i, s, t) => b.tool = Tool::Helix(i, -s, t),
            // A branch leans to its own right; turned half round it leans the other way.
            Tool::Limb(..) => b.rot += 180.0,
            _ => {}
        }
        if let Some(s) = b.swing.as_mut() {
            s.side = -s.side;
            if let Some(p) = s.pivot.as_mut() {
                p[0] = -p[0];
            }
        }
    }
}

/// Mirror blocks front to back (across z = 0): left to right, then half a turn.
pub fn mirror_z(v: &mut [Block]) {
    mirror_x(v);
    for b in v.iter_mut() {
        b.at[0] = -b.at[0];
        b.at[2] = -b.at[2];
        b.rot += 180.0;
    }
}

/// Named stairs that turn: does the drawing turn left as you climb (None = no turn)?
pub fn natural_turn_left(feature: &str) -> Option<bool> {
    match feature {
        "l shaped stairs" | "switchback stairs" | "winder stairs" => Some(false),
        "helical stairs" | "spiral ramp" => Some(true),
        _ => None,
    }
}

pub(crate) fn moved(b: &[Block], x: f32, y: f32, z: f32, rot: f32) -> Vec<Block> {
    b.iter()
        .map(|k| {
            let mut k = k.clone();
            let (a, c) = turn(k.at[0], k.at[2], rot);
            k.at = [a + x, k.at[1] + y, c + z];
            k.rot += rot;
            k
        })
        .collect()
}

fn unit_blocks(u: &Unit) -> Vec<Block> {
    let mut v = Vec::new();
    let (w, d, h) = (u.w, u.d, u.h);
    let bevelled = u.bevel > 0.001 && matches!(u.base, Base::Box | Base::Platform);
    let body_h = if bevelled { (h - u.bevel).max(0.01) } else { h };
    match u.base {
        Base::Box if u.is_shell() => shell(&mut v, u, body_h),
        Base::Box => v.push(blk(Tool::Box, [0.0; 3], [w, body_h, d])),
        Base::Wall if u.hinged() != HingeEdge::None => v = hinged_flats(u),
        Base::Wall => wall(&mut v, w, h, d, 0.0, 0.0, &u.openings.iter().collect::<Vec<_>>(), u.dado),
        Base::Arch => {
            arch(&mut v, u);
        }
        Base::Platform if u.style == Style::Deck => v = furniture::legged_deck(u),
        Base::Platform => {
            let deck = 0.025f32.min(body_h * 0.3);
            v.push(blk(Tool::Box, [0.0; 3], [w, body_h - deck, d]));
            let mut top = blk(Tool::Box, [0.0, body_h - deck, 0.0], [w, deck, d]);
            top.finish = Some(Finish { kind: u.finish.kind, color: u.finish.color.map(|x| x.saturating_sub(18)) });
            v.push(top);
        }
        Base::Stairs => {
            v.push(blk(Tool::Stairs(u.treads.clamp(1, 60) as u8), [0.0; 3], [w, h, d]));
            if u.rail {
                v.extend(crate::rails::straight(u));
            }
        }
        Base::Ramp => v.push(blk(Tool::Ramp, [0.0; 3], [w, h, d])),
        Base::Cylinder => v.push(curves::drum(u, h)),
        Base::Cone => v.push(blk(Tool::Cone, [0.0; 3], [w, h, d])),
        Base::Sphere => v.push(blk(Tool::Sphere, [0.0; 3], [w, h, d])),
        Base::Column if u.style != Style::Plain => column(&mut v, u),
        Base::Column => {
            // Square base, round foot, shaft, round neck, square top.
            let b = (w * 0.35).min(h * 0.1);
            v.push(blk(Tool::Box, [0.0; 3], [w, b * 0.6, d]));
            v.push(blk(Tool::Cylinder, [0.0, b * 0.6, 0.0], [w * 0.92, b * 0.4, d * 0.92]));
            v.push(blk(Tool::Cylinder, [0.0, b, 0.0], [w * 0.74, h - 2.0 * b, d * 0.74]));
            v.push(blk(Tool::Cylinder, [0.0, h - b, 0.0], [w * 0.92, b * 0.4, d * 0.92]));
            v.push(blk(Tool::Box, [0.0, h - b * 0.6, 0.0], [w, b * 0.6, d]));
        }
        Base::Table => v = furniture::table(u),
        Base::Crate => {
            let e = (w.min(d).min(h) * 0.12).min(0.08);
            let i = e * 0.35;
            v.push(blk(Tool::Box, [0.0, i, 0.0], [w - 2.0 * i, h - 2.0 * i, d - 2.0 * i]));
            let mut edge = |at: [f32; 3], size: [f32; 3]| {
                let mut b = blk(Tool::Box, at, size);
                b.finish = Some(Finish { kind: u.finish.kind, color: u.finish.color.map(|x| x.saturating_sub(34)) });
                v.push(b);
            };
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                edge([sx * (w - e) * 0.5, 0.0, sz * (d - e) * 0.5], [e, h, e]);
            }
            for y in [0.0, h - e] {
                for s in [-1.0, 1.0] {
                    edge([0.0, y, s * (d - e) * 0.5], [w - 2.0 * e, e, e]);
                    edge([s * (w - e) * 0.5, y, 0.0], [e, e, d - 2.0 * e]);
                }
            }
        }
        Base::Frame => {
            let p = (w.min(h) * 0.12).clamp(0.02, 0.2).min(w * 0.4);
            for s in [-1.0, 1.0] {
                v.push(blk(Tool::Box, [s * (w - p) * 0.5, 0.0, 0.0], [p, h, d]));
            }
            v.push(blk(Tool::Box, [0.0, h - p, 0.0], [w - 2.0 * p, p, d]));
            // Tall frames are portals you walk through; small ones have a bottom rail.
            if h < 1.8 {
                v.push(blk(Tool::Box, [0.0; 3], [w - 2.0 * p, p, d]));
            }
        }
        Base::CurvedWall => v = curves::curved_wall(u),
        Base::SCurve => v = curves::s_curve(u),
        Base::CurvedPlatform => v = curves::curved_platform(u),
        Base::Disc => v = curves::disc(u),
        Base::Ring => v = curves::round_ring(u),
        Base::CurvedStairs => v = curves::curved_stairs(u),
        Base::SpiralStairs => v = curves::spiral_stairs(u),
        Base::Vault => v = curves::vault(u),
        Base::Dome => v = curves::dome(u),
        Base::Rotunda => v = curves::rotunda(u),
        Base::Truss => v = curves::truss(u),
        Base::Beam => v.push(blk(Tool::Box, [0.0; 3], [w, h, d])),
        Base::Backdrop | Base::Cyc => v = cloth::backdrop(u),
        Base::Curtain => v = cloth::curtain(u),
        Base::Border => v = cloth::border(u),
        Base::Batten => v = cloth::batten(u),
        Base::Tree => v = nature::tree(u),
        Base::Stump => v = nature::stump(u),
        Base::Log => v = nature::log(u),
        Base::Bush => v = nature::bush(u),
        Base::Hedge => v = nature::hedge(u),
        Base::Topiary => v = nature::topiary(u),
        Base::PottedPlant => v = nature::potted(u),
        Base::Fern => v = nature::fern(u),
        Base::Grass => v = nature::grass(u),
        Base::Flowers => v = nature::flowers(u),
        Base::Vine => v = nature::vine(u),
        Base::HangingFoliage => v = nature::hanging(u),
        Base::Rock => v = nature::rocks(u),
        Base::Cliff => v = nature::cliff(u),
        Base::Wagon => v = furniture::wagon(u),
        Base::Balcony => v = furniture::balcony(u),
        Base::Rail => v = furniture::rail(u),
        Base::Desk => v = furniture::desk(u),
        Base::Counter => v = furniture::counter(u),
        Base::Chair => v = furniture::chair(u),
        Base::Sofa => v = furniture::sofa(u),
        Base::Bed => v = furniture::bed(u),
        Base::Shelves => v = furniture::shelves(u),
        Base::Cabinet => v = furniture::cabinet(u),
        Base::Barrel => v = furniture::barrel(u),
        Base::Chest => v = furniture::chest(u),
        Base::Piano => v = furniture::grand_piano(u),
        Base::Scenic | Base::ScenicFlat | Base::ScenicRound => {
            v = scenic::blocks(u);
            // Named stairs turn the way they are set to, whichever way they were drawn.
            if natural_turn_left(&u.feature).map(|l| l != u.turn_left).unwrap_or(false) {
                mirror_x(&mut v);
            }
        }
    }
    if u.cornice && matches!(u.base, Base::Box | Base::Wall) {
        let mut k = blk(Tool::Box, [0.0, h - 0.14f32.min(h * 0.2), 0.0], [w + 0.1, 0.14f32.min(h * 0.2), d + 0.1]);
        k.finish = Some(TRIM);
        if u.base == Base::Wall || u.roof.is_none() {
            v.push(k);
        }
    }
    if bevelled {
        let b = h - body_h;
        v.push(blk(Tool::Bevel((1.0 - 2.0 * b / w).max(0.05), (1.0 - 2.0 * b / d).max(0.05)), [0.0, body_h, 0.0], [w, b, d]));
    }
    if let Some(r) = &u.roof {
        // A round tower's walls are thin, but its roof is as deep as it is wide.
        let round = u.base == Base::CurvedWall;
        roof(&mut v, w, if round { w } else { d }, h, r, if round { Base::Cylinder } else { u.base });
    }
    crate::dressing::dress(&mut v, u);
    v
}

/// Flats hinged on an edge, down the middle (a book flat) or in a pair meeting in the middle.
/// Shut, they stand in a straight line; open, they swing out to the audience (or in).
fn hinged_flats(u: &Unit) -> Vec<Block> {
    let (w, d, h) = (u.w, u.d, u.h);
    let open = u.swing();
    let mut v = Vec::new();
    let outwards = !u.swing_in;
    let leaf = |v: &mut Vec<Block>, a: f32, b: f32, side: i8, deg: f32, max: f32, label: &str| {
        let mut k = blk(Tool::Box, [(a + b) * 0.5, 0.0, 0.0], [(b - a).max(0.02), h, d]);
        k.swing = Some(Swing { outwards, max_deg: max, ..Swing::new(side, deg, label, None) });
        v.push(k);
    };
    let hinges = |v: &mut Vec<Block>, x: f32| {
        for y in [0.12, 0.5, 0.88] {
            let mut k = blk(Tool::Cylinder, [x, h * y - 0.07, 0.0], [0.03, 0.14, 0.03]);
            k.finish = Some(IRON);
            v.push(k);
        }
    };
    let half = w * 0.5;
    match u.hinged() {
        HingeEdge::Left => {
            leaf(&mut v, -half, half, -1, open, 180.0, "Flat");
            hinges(&mut v, -half);
        }
        HingeEdge::Right => {
            leaf(&mut v, -half, half, 1, open, 180.0, "Flat");
            hinges(&mut v, half);
        }
        HingeEdge::Pair => {
            leaf(&mut v, -half, 0.0, -1, open, 180.0, "Left flat");
            leaf(&mut v, 0.0, half, 1, open, 180.0, "Right flat");
            hinges(&mut v, -half);
            hinges(&mut v, half);
        }
        HingeEdge::Centre | HingeEdge::None => {
            // Each leaf turns half the fold.
            let k = (open * 0.5).min(90.0);
            leaf(&mut v, -half, 0.0, 1, k, 90.0, "Left leaf");
            leaf(&mut v, 0.0, half, -1, k, 90.0, "Right leaf");
            hinges(&mut v, 0.0);
        }
    }
    v
}

/// An arch to walk through: round, pointed, flattened or a grand proscenium.
fn arch(v: &mut Vec<Block>, u: &Unit) {
    let (w, d, h) = (u.w, u.d, u.h);
    let grand = u.style == Style::Grand;
    let pier = if grand { (w * 0.1).clamp(0.2, 1.2) } else { (w * 0.16).clamp(0.05, 0.4) };
    let head = pier.min(h * 0.2);
    let gap = (w - 2.0 * pier).max(0.05);
    // How tall the curved part is.
    let rise = match u.style {
        Style::Grand => (gap * 0.1).min(h * 0.12),
        Style::Ellipse => (gap * 0.28).min(h * 0.4),
        Style::Gothic => (gap * 0.87).min((h - head) * 0.6),
        _ => (gap * 0.5).min((h - head) * 0.6),
    };
    for s in [-1.0, 1.0] {
        v.push(blk(Tool::Box, [s * (w - pier) * 0.5, 0.0, 0.0], [pier, h, d]));
    }
    v.push(blk(Tool::Box, [0.0, h - head, 0.0], [gap, head, d]));
    let top = if u.style == Style::Gothic { Tool::GothicTop } else { Tool::ArchTop };
    v.push(blk(top, [0.0, h - head - rise, 0.0], [gap, rise, d]));
    if grand {
        // Gilded mouldings and a centrepiece.
        let gold = Finish { kind: FinishKind::Painted, color: [204, 168, 80] };
        let mut g = |x: f32, y: f32, size: [f32; 3]| {
            let mut b = blk(Tool::Box, [x, y, 0.0], size);
            b.finish = Some(gold);
            v.push(b);
        };
        let m = (pier * 0.14).max(0.04);
        for s in [-1.0, 1.0] {
            g(s * (gap * 0.5 + m * 0.5 - 0.012), 0.0, [m, h - head - rise, d + 0.08]);
            g(s * (w * 0.5 - m * 0.5 + 0.012), 0.0, [m, h, d + 0.08]);
            g(s * (w - pier) * 0.5, 0.0, [pier + 0.06, pier * 0.5, d + 0.12]);
        }
        g(0.0, h - m + 0.012, [w + 0.06, m, d + 0.12]);
        g(0.0, h - head * 0.5, [gap, m * 0.6, d + 0.08]);
        g(0.0, h - head, [pier * 1.2, head * 0.9, d + 0.16]);
    }
}

/// Pilasters, pedestals and posts.
fn column(v: &mut Vec<Block>, u: &Unit) {
    let (w, d, h) = (u.w, u.d, u.h);
    match u.style {
        Style::Post => v.push(blk(Tool::Box, [0.0; 3], [w, h, d])),
        Style::Pedestal => {
            let b = (h * 0.14).min(0.16);
            v.push(blk(Tool::Box, [0.0; 3], [w, b, d]));
            v.push(blk(Tool::Box, [0.0, b, 0.0], [w * 0.8, h - 2.0 * b, d * 0.8]));
            v.push(blk(Tool::Box, [0.0, h - b, 0.0], [w, b, d]));
        }
        _ => {
            let b = (w * 0.4).min(h * 0.08);
            v.push(blk(Tool::Box, [0.0; 3], [w, b, d]));
            v.push(blk(Tool::Box, [0.0, b, 0.0], [w * 0.78, h - 2.0 * b, d * 0.8]));
            v.push(blk(Tool::Box, [0.0, h - b, 0.0], [w, b, d]));
            for k in [-0.22, 0.0, 0.22] {
                let mut f = blk(Tool::Box, [w * k, b * 1.3, d * 0.4], [w * 0.06, h - 2.6 * b, 0.04]);
                f.finish = Some(darker(u.finish, 30));
                v.push(f);
            }
        }
    }
}

/// A hollow box: four walls (cut for doors and windows) and a top.
fn shell(v: &mut Vec<Block>, u: &Unit, h: f32) {
    let (w, d, t) = (u.w, u.d, u.wall_t);
    let gone = |f: Face| u.open.contains(&f) || (!f.is_wall() && u.openings.iter().any(|o| o.face == f));
    let on = |f: Face| -> Vec<&Opening> { u.openings.iter().filter(|o| o.face == f).collect() };
    let top_on = u.roof.is_none() && u.bevel <= 0.001 && !gone(Face::Top);
    let wall_h = if top_on { (h - t).max(0.02) } else { h };
    if !gone(Face::Front) {
        wall(v, w, wall_h, t, 0.0, (d - t) * 0.5, &on(Face::Front), u.dado);
    }
    if !gone(Face::Back) {
        wall(v, w, wall_h, t, 180.0, (d - t) * 0.5, &on(Face::Back), u.dado);
    }
    // Side walls run between the front and back walls that are there.
    let z1 = d * 0.5 - if gone(Face::Front) { 0.0 } else { t };
    let z0 = -d * 0.5 + if gone(Face::Back) { 0.0 } else { t };
    let (len, mid) = ((z1 - z0).max(0.01), (z0 + z1) * 0.5);
    for (f, rot) in [(Face::Left, -90.0), (Face::Right, 90.0)] {
        if gone(f) {
            continue;
        }
        // Openings are measured from the middle of the whole side; this wall's middle is at `mid`.
        let shift = if f == Face::Left { -mid } else { mid };
        let os: Vec<Opening> = on(f)
            .into_iter()
            .map(|o| {
                let mut o = o.clone();
                o.w = o.w.min(len - 0.02).max(0.01);
                let room = ((len - o.w) * 0.5).max(0.0);
                o.x = (o.x + shift).clamp(-room, room);
                o
            })
            .collect();
        let mut side = Vec::new();
        wall(&mut side, len, wall_h, t, rot, (w - t) * 0.5, &os.iter().collect::<Vec<_>>(), u.dado);
        for b in side.iter_mut() {
            b.at[2] += mid;
        }
        v.extend(side);
    }
    if top_on {
        v.push(blk(Tool::Box, [0.0, h - t, 0.0], [w, t, d]));
    }
}

/// One wall, `len` long, `h` high and `t` thick, standing `out` from the middle and facing
/// `rot` (0 = front, 180 = back, -90 = left, 90 = right), with openings cut through it.
pub(crate) fn wall(v: &mut Vec<Block>, len: f32, h: f32, t: f32, rot: f32, out: f32, openings: &[&Opening], dado: bool) {
    // A block at `u` along the wall and `y` up.
    let put = |tool: Tool, u: f32, y: f32, size: [f32; 3]| -> Block {
        let (x, z) = turn(u, out, rot);
        let mut b = blk(tool, [x, y, z], size);
        b.rot = rot;
        b
    };
    let pier = |v: &mut Vec<Block>, a: f32, b: f32| {
        if b - a <= 0.002 {
            return;
        }
        v.push(put(Tool::Box, (a + b) * 0.5, 0.0, [b - a, h, t]));
        if dado {
            // Panelling, with a rail along the top of it.
            let top = 0.9f32.min(h * 0.45);
            for (y, hh, d) in [(0.0, top, 0.03), (top, 0.06, 0.06), (0.0, 0.12, 0.05)] {
                let mut k = put(Tool::Box, (a + b) * 0.5, y, [b - a, hh, t + d]);
                k.finish = Some(TRIM);
                v.push(k);
            }
        }
    };
    let mut os: Vec<&Opening> = openings.to_vec();
    os.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut cur = -len * 0.5;
    for o in &os {
        let u0 = (o.x - o.w * 0.5).max(cur);
        let u1 = (o.x + o.w * 0.5).min(len * 0.5);
        if u1 - u0 < 0.01 {
            continue;
        }
        let (uw, um) = (u1 - u0, (u0 + u1) * 0.5);
        pier(v, cur, u0);
        cur = u1;
        let (y0, y1) = (o.sill.min(h), (o.sill + o.h).min(h));
        if y0 > 0.002 {
            v.push(put(Tool::Box, um, 0.0, [uw, y0, t]));
        }
        if h - y1 > 0.002 {
            v.push(put(Tool::Box, um, y1, [uw, h - y1, t]));
        }
        // Rounded top: the arch panel fills the corners of the opening.
        let rise = arch_rise(o, uw, y0, y1);
        if rise > 0.0 {
            v.push(put(Tool::ArchTop, um, y1 - rise, [uw, rise, t]));
        }
        let (x, z) = turn(um, out, rot);
        v.extend(moved(&infill(o, uw, y0, y1, t), x, 0.0, z, rot));
    }
    pier(v, cur, len * 0.5);
}

/// How much of the top of an opening is taken up by its rounded head.
fn arch_rise(o: &Opening, w: f32, y0: f32, y1: f32) -> f32 {
    if o.arched && o.kind != OpeningKind::Rose {
        (w * 0.5).min((y1 - y0) * 0.6)
    } else {
        0.0
    }
}

/// What goes in an opening `w` wide, from `y0` up to `y1`, in a wall `t` thick: the frame, the
/// door, the glass, the drape. Flat, centred, facing +Z.
pub(crate) fn infill(o: &Opening, w: f32, y0: f32, y1: f32, t: f32) -> Vec<Block> {
    let mut v: Vec<Block> = Vec::new();
    let rise = arch_rise(o, w, y0, y1);
    let clear = y1 - rise;
    let boxed = |x: f32, y: f32, z: f32, size: [f32; 3], f: Finish| {
        let mut b = blk(Tool::Box, [x, y, z], size);
        b.finish = Some(f);
        b
    };
    if o.reveal > 0.005 {
        // A lining behind the wall, so it looks as thick as a real one.
        let (d, k) = (o.reveal, 0.03);
        let z = -(t + d) * 0.5;
        for s in [-1.0, 1.0] {
            v.push(boxed(s * (w + k) * 0.5, y0, z, [k, y1 - y0, d], TRIM));
        }
        v.push(boxed(0.0, y1, z, [w + 2.0 * k, k, d], TRIM));
        if y0 > 0.05 {
            v.push(boxed(0.0, y0 - k, z, [w + 2.0 * k, k, d], TRIM));
        }
    }
    if o.kind == OpeningKind::Rose {
        let hh = y1 - y0;
        v.push(blk(Tool::RoundHole, [0.0, y0, 0.0], [w, hh, t]));
        let glass = o.finish.unwrap_or(Finish { kind: FinishKind::Glass, color: [150, 170, 214] });
        v.push(boxed(0.0, y0 + hh * 0.03, 0.0, [w * 0.94, hh * 0.94, 0.012], Finish { kind: FinishKind::Glass, ..glass }));
        // Tracery: spokes and a small ring of stone in the middle.
        let bar = (w * 0.05).clamp(0.02, 0.07);
        v.push(boxed(0.0, y0 + hh * 0.03, 0.0, [bar, hh * 0.94, 0.04], TRIM));
        v.push(boxed(0.0, y0 + (hh - bar) * 0.5, 0.0, [w * 0.94, bar, 0.04], TRIM));
        for r in [90.0, -90.0] {
            let mut s = blk(Tool::Slant((bar * 1.4 / (hh * 0.68)).min(0.5)), [0.0, y0 + hh * 0.16, 0.0], [0.035, hh * 0.68, w * 0.68]);
            s.rot = r;
            s.finish = Some(TRIM);
            v.push(s);
        }
        let mut hub = blk(Tool::RoundHole, [0.0, y0 + hh * 0.36, 0.0], [w * 0.28, hh * 0.28, 0.05]);
        hub.finish = Some(TRIM);
        v.push(hub);
        return v;
    }
    let mut f = 0.0;
    if o.frame {
        f = 0.05f32.min(w * 0.12);
        let deep = t + 0.04;
        for s in [-1.0, 1.0] {
            v.push(boxed(s * (w - f) * 0.5, y0, 0.0, [f, clear - y0, deep], TRIM));
        }
        if rise <= 0.0 {
            v.push(boxed(0.0, y1 - f, 0.0, [w - 2.0 * f, f, deep], TRIM));
        }
        if matches!(o.kind, OpeningKind::Window) {
            v.push(boxed(0.0, y0, 0.0, [w - 2.0 * f, f, deep + 0.03], TRIM));
        }
    }
    if o.shutters {
        for s in [-1.0, 1.0] {
            let sw = w * 0.5;
            v.push(boxed(s * (w + sw) * 0.5, y0, t * 0.5 + 0.02, [sw - 0.02, y1 - y0, 0.03], o.finish.unwrap_or(DOOR)));
            for i in 0..5 {
                v.push(boxed(s * (w + sw) * 0.5, y0 + (y1 - y0) * (0.08 + 0.18 * i as f32), t * 0.5 + 0.04, [sw - 0.1, (y1 - y0) * 0.1, 0.012], darker(o.finish.unwrap_or(DOOR), 20)));
            }
        }
    }
    let inner_w = w - 2.0 * f;
    let head = if rise > 0.0 { 0.0 } else { f };
    match o.kind {
        OpeningKind::Door => {
            let leaf_h = (clear - head - y0 - 0.01).max(0.05);
            let lt = 0.04f32.min(t.max(0.02));
            let n = if o.double { 2 } else { 1 };
            let (open_l, open_r) = o.leaf_open();
            let split = if n == 2 { o.split } else { 1.0 };
            for k in 0..n {
                let side: i8 = if k == 0 { -1 } else { 1 };
                let s = side as f32;
                // Leaf k runs from a to b across the opening.
                let (a, b) = if k == 0 { (-inner_w * 0.5, -inner_w * 0.5 + inner_w * split) } else { (-inner_w * 0.5 + inner_w * split, inner_w * 0.5) };
                let lw = (b - a - 0.006).max(0.02);
                let lu = (a + b) * 0.5;
                let label = if n == 1 { "Door" } else if k == 0 { "Left door" } else { "Right door" };
                let open = if k == 0 { open_l } else { open_r };
                let swing = |pivot| Swing { outwards: !o.inward, ..Swing::new(side, open, label, pivot) };
                let mut leaf = boxed(lu, y0 + 0.005, 0.0, [lw, leaf_h, lt], o.finish.unwrap_or(DOOR));
                leaf.swing = Some(swing(None));
                v.push(leaf);
                // The handle swings with the leaf.
                let du = -s * (lw * 0.5 - 0.07f32.min(lw * 0.2));
                let mut handle = boxed(lu + du, y0 + (leaf_h * 0.5).min(1.0), 0.0, [0.03, 0.1f32.min(leaf_h * 0.1), lt + 0.08], BRASS);
                handle.swing = Some(swing(Some([s * lw * 0.5 - du, 0.0, 0.0])));
                v.push(handle);
            }
        }
        OpeningKind::FlatDoors => {
            // Two flats as thick as the wall, hinged on the jambs, meeting in the middle with
            // nothing between them.
            let leaf_h = (clear - y0).max(0.05);
            let (open_l, open_r) = o.leaf_open();
            let face = o.finish.unwrap_or(Finish { kind: FinishKind::Painted, color: [198, 188, 164] });
            let meet = -w * 0.5 + w * o.split;
            for (k, (a, b)) in [(-w * 0.5, meet), (meet, w * 0.5)].into_iter().enumerate() {
                let side: i8 = if k == 0 { -1 } else { 1 };
                let s = side as f32;
                let lw = (b - a).max(0.02);
                let lu = (a + b) * 0.5;
                let label = if k == 0 { "Left flat" } else { "Right flat" };
                let open = if k == 0 { open_l } else { open_r };
                let swing = |pivot| Swing { outwards: !o.inward, max_deg: 180.0, ..Swing::new(side, open, label, pivot) };
                let mut leaf = boxed(lu, y0, 0.0, [lw, leaf_h, t], face);
                leaf.finish = o.finish;
                leaf.swing = Some(swing(None));
                v.push(leaf);
                // Meeting stiles: a batten down each inside edge, on the face that shows.
                let fz = if o.inward { -1.0 } else { 1.0 };
                let stile = 0.05f32.min(lw * 0.2);
                let su = lu - s * (lw - stile) * 0.5;
                let mut st = boxed(su, y0, fz * (t * 0.5 + 0.006), [stile, leaf_h, 0.012], darker(face, 30));
                st.swing = Some(swing(Some([s * lw * 0.5 + (lu - su), 0.0, -fz * (t * 0.5 + 0.006)])));
                v.push(st);
                // Hinges on the jamb side.
                for y in [0.12, 0.5, 0.88] {
                    v.push(boxed(lu + s * lw * 0.5, y0 + leaf_h * y - 0.07, fz * t * 0.5, [0.03, 0.14, 0.03], IRON));
                }
            }
        }
        OpeningKind::Window => {
            // Right up into a rounded top: the panel above hides the corners.
            let (gy, gh) = (y0 + f, (if rise > 0.0 { y1 } else { clear } - y0 - f - head).max(0.02));
            v.push(boxed(0.0, gy, 0.0, [inner_w, gh, 0.012], o.finish.filter(|x| x.kind == FinishKind::Glass).unwrap_or(Finish::of(FinishKind::Glass))));
            let bar = 0.025f32.min(inner_w * 0.1);
            for (by, bw, bh) in [(gy, bar, gh), (gy + gh * 0.5 - bar * 0.5, inner_w, bar)] {
                v.push(boxed(0.0, by, 0.0, [bw, bh, 0.03], TRIM));
            }
        }
        OpeningKind::Curtain => {
            let mut b = blk(Tool::Drape((inner_w * 6.0).max(2.0)), [0.0, y0, 0.0], [inner_w, y1 - y0, 0.12]);
            b.finish = Some(o.finish.unwrap_or(Finish::of(FinishKind::Curtain)));
            v.push(b);
        }
        OpeningKind::Doorway | OpeningKind::Cutout | OpeningKind::Rose => {}
    }
    v
}

fn roof(v: &mut Vec<Block>, w: f32, d: f32, y: f32, r: &Roof, base: Base) {
    let ov = r.overhang;
    let pitch = r.pitch.max(1.0).to_radians();
    let m = pitch.tan();
    let (rw, rd) = (w + 2.0 * ov, d + 2.0 * ov);
    let mut tiles = |b: Block| {
        let mut b = b;
        b.finish = Some(r.finish);
        v.push(b);
    };
    match r.kind {
        RoofKind::Gable => {
            // `a` = the span the triangle covers, `b` = the length of the ridge.
            let (a, b, rot) = if r.ridge_across { (d, w, 90.0) } else { (w, d, 0.0) };
            // The slopes sit on top: their underside passes through the top edges of the walls.
            let inner = a * 0.5 + ov;
            let outer = inner + r.thick / pitch.cos() / m;
            let mut s = blk(Tool::GableShell(inner / outer), [0.0, y - ov * m, 0.0], [2.0 * outer, outer * m, b + 2.0 * ov]);
            s.rot = rot;
            tiles(s);
            // The triangle of wall under them, in the walls' own finish.
            let mut g = blk(Tool::Gable, [0.0, y, 0.0], [a, a * 0.5 * m, b]);
            g.rot = rot;
            v.push(g);
        }
        RoofKind::Hip | RoofKind::Pyramid => {
            let (short, long, rot) = if rd >= rw { (rw, rd, 0.0) } else { (rd, rw, 90.0) };
            let ridge = if r.kind == RoofKind::Pyramid { 0.0 } else { 1.0 - short / long };
            tiles(blk(Tool::Box, [0.0, y, 0.0], [rw, r.thick, rd]));
            let mut h = blk(Tool::Hip(ridge), [0.0, y + r.thick, 0.0], [short, short * 0.5 * m, long]);
            h.rot = rot;
            tiles(h);
        }
        RoofKind::Flat => tiles(blk(if base.is_round() { Tool::Cylinder } else { Tool::Box }, [0.0, y, 0.0], [rw, r.thick, rd])),
        RoofKind::Sloped => {
            tiles(blk(Tool::Box, [0.0, y, 0.0], [rw, r.thick, rd]));
            tiles(blk(Tool::Ramp, [0.0, y + r.thick, 0.0], [rw, rd * m, rd]));
        }
        RoofKind::Cone => tiles(blk(Tool::Cone, [0.0, y, 0.0], [rw, rw.min(rd) * 0.5 * m, rd])),
    }
}
