// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Pianos of every sort, with lids and fallboards (the cover over the keys) that open, and
//! light fittings to hang up or put on a wall.

use super::*;

const CAT: &str = "Furniture";
const BLACK: [u8; 3] = [24, 24, 28];
const IVORY: [u8; 3] = [240, 236, 224];
const IRON: [u8; 3] = [58, 60, 66];
const WARM: [u8; 3] = [255, 220, 160];

/// Finishes a piano comes in.
pub const FINISHES: [(&str, [u8; 3]); 6] = [("Ebony", BLACK), ("Mahogany", [104, 54, 38]), ("Walnut", [92, 62, 42]), ("Oak", [146, 104, 64]), ("White", [236, 234, 228]), ("Ivory", [226, 214, 186])];

pub fn is_piano(name: &str) -> bool {
    name.to_lowercase().contains("piano") && !name.to_lowercase().contains("bench")
}

/// Polished.
fn shiny(mut v: Vec<Part>) -> Vec<Part> {
    for p in v.iter_mut().filter(|p| p.color.is_none()) {
        p.shine = Some(0.4);
    }
    v
}

/// A keyboard `w` long facing the audience, its front edge at `z` and its top at `y`.
fn keys(w: f32, y: f32, z: f32, deep: f32) -> Vec<Part> {
    let mut v = vec![bx(0.0, y - 0.02, z - deep * 0.5, w, 0.02, deep).c(IVORY)];
    let n = ((w / 0.0235) as usize).clamp(8, 52);
    for i in 1..n {
        let x = (i as f32 / n as f32 - 0.5) * w;
        // Black keys in twos and threes.
        if matches!(i % 7, 1 | 2 | 4 | 5 | 6) {
            v.push(bx(x, y, z - deep * 0.68, w / n as f32 * 0.5, 0.012, deep * 0.6).c(BLACK));
        }
    }
    v
}
/// The cover over the keys: lifts about its back edge.
fn fallboard(w: f32, y: f32, z: f32, deep: f32, open: f32) -> Part {
    lid(bx(0.0, y + 0.02, z - deep * 0.5, w, 0.018, deep), open, 100.0, "Fallboard")
}
fn pedals(z: f32, n: usize) -> Vec<Part> {
    (0..n).map(|i| bx((i as f32 - (n - 1) as f32 * 0.5) * 0.09, 0.03, z, 0.035, 0.015, 0.14).c([196, 160, 84]).m(Material::Metal)).collect()
}

/// An upright, its keys to the audience.
fn upright(w: f32, h: f32, d: f32, legs: bool) -> Vec<Part> {
    let body = d - 0.28;
    let (bz, kz) = (-d * 0.5 + body * 0.5, d * 0.5);
    let ky = 0.72;
    let mut v = vec![bx(0.0, 0.06, bz, w, h - 0.09, body), bx(0.0, 0.0, bz, w, 0.06, body + 0.06), lid(bx(0.0, h - 0.03, bz, w + 0.02, 0.03, body + 0.02), 0.0, 80.0, "Top lid")];
    v.push(bx(0.0, ky - 0.1, kz - 0.14, w, 0.08, 0.28));
    for s in [-1.0, 1.0] {
        v.push(bx(s * (w * 0.5 - 0.04), ky - 0.02, kz - 0.14, 0.08, 0.14, 0.28));
        if legs {
            v.push(part(Shape::Taper(1.5), s * (w * 0.5 - 0.07), 0.0, kz - 0.06, 0.07, ky - 0.1, 0.07));
        }
    }
    v.extend(keys(w - 0.2, ky, kz - 0.02, 0.15));
    v.push(fallboard(w - 0.18, ky, kz - 0.02, 0.18, 85.0));
    // The music desk.
    v.push(bx(0.0, (ky + 0.16).min(h - 0.2), -d * 0.5 + body + 0.015, w * 0.45, (h - ky - 0.24).clamp(0.06, 0.26), 0.02));
    v.extend(pedals(-d * 0.5 + body + 0.08, 3));
    v
}

/// A grand: keys stage right, straight side upstage, so its lid opens to the audience.
fn grand(len: f32, w: f32) -> Vec<Part> {
    let (leg, case, top) = (0.62, 0.3, 0.92);
    let z0 = -w * 0.5;
    // How deep the case is at `t` = 0 (keys) to 1 (tail).
    let deep = |t: f32| if t < 0.4 { w } else { w * (1.0 - 0.52 * ((t - 0.4) / 0.6).powf(1.4)) };
    let mut v = Vec::new();
    let n = 14;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = -len * 0.5 + 0.3 + (len - 0.3) * t;
        let sl = (len - 0.3) / n as f32 + 0.002;
        let d = deep(t);
        v.push(bx(x, leg, z0 + d * 0.5, sl, case, d));
        v.push(bx(x, leg + case - 0.02, z0 + d * 0.5, sl, 0.015, d - 0.08).c([150, 104, 44]));
        // The lid, hinged along the straight side.
        let mut l = bx(x, top, z0 + d * 0.5, sl, 0.025, d + 0.02);
        l.hinge = Some(Hinge { side: 0, open_deg: 38.0, outwards: true, max_deg: 45.0, label: "Lid".into(), pivot: Some([0.0, 0.0, -d * 0.5]), slide: 0.0 });
        v.push(l);
    }
    // The keyboard end, turned to face stage right.
    let mut k = keys(w - 0.22, leg + 0.12, 0.15, 0.15);
    k.push(bx(0.0, leg, 0.0, w, 0.1, 0.32));
    k.push(fallboard(w - 0.2, leg + 0.12, 0.15, 0.17, 95.0));
    for p in &mut k {
        let o = v3(p.offset[0], p.offset[1], p.offset[2]).rot_y(-90.0);
        p.offset = [o.x - len * 0.5 + 0.16, o.y, o.z];
        p.rot = -90.0;
    }
    v.extend(k);
    v.push(bx(-len * 0.5 + 0.4, top, z0 + w * 0.5, 0.03, 0.2, w * 0.45));
    // Legs, and the pedals on their lyre.
    for (x, z) in [(-len * 0.5 + 0.35, w * 0.5 - 0.15), (-len * 0.5 + 0.35, -w * 0.5 + 0.15), (len * 0.5 - 0.3, z0 + 0.28)] {
        v.push(part(Shape::Taper(1.5), x, 0.0, z, 0.15, leg, 0.15));
    }
    v.push(bx(-len * 0.5 + 0.38, 0.05, 0.0, 0.05, leg - 0.05, 0.18));
    for z in [-0.08, 0.0, 0.08] {
        v.push(bx(-len * 0.5 + 0.3, 0.05, z, 0.14, 0.015, 0.03).c([196, 160, 84]).m(Material::Metal));
    }
    v
}

pub fn items() -> Vec<LibItem> {
    let pw = Material::PaintedWood;
    let tim = Material::Timber;
    let mut v = Vec::new();
    let mut add = |name: &str, m: Material, c: [u8; 3], parts: Vec<Part>| v.push(fixed(name, CAT, m, c, shiny(parts)));
    add("Spinet piano", tim, [104, 54, 38], upright(1.47, 0.93, 0.6, true));
    add("Console piano", tim, [92, 62, 42], upright(1.47, 1.07, 0.61, true));
    add("Studio piano", tim, [146, 104, 64], upright(1.48, 1.17, 0.63, false));
    add("Full upright piano", pw, BLACK, upright(1.52, 1.32, 0.67, true));
    add("Petite grand piano (1.4 m)", pw, BLACK, grand(1.4, 1.42));
    add("Baby grand piano (1.8 m)", pw, BLACK, grand(1.8, 1.48));
    add("Parlour grand piano (1.9 m)", tim, [104, 54, 38], grand(1.9, 1.5));
    add("Ballroom grand piano (2.25 m)", pw, BLACK, grand(2.25, 1.52));
    add("Concert grand piano (2.75 m)", pw, BLACK, grand(2.75, 1.58));
    add("Concert grand piano (3.7 m)", pw, BLACK, grand(3.7, 1.6));

    // Period: a long box with heavy turned legs, keys on the long side.
    let (w, d, y) = (2.05, 0.96, 0.62);
    let mut p = vec![bx(0.0, y, -0.06, w, 0.3, d - 0.12), lid(bx(0.0, y + 0.3, -0.06, w + 0.04, 0.035, d - 0.08), 30.0, 60.0, "Lid"), bx(0.0, y, d * 0.5 - 0.1, w, 0.1, 0.2)];
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, z) = (a * (w * 0.5 - 0.16), b * (d * 0.5 - 0.16));
        p.extend([part(Shape::Taper(1.6), x, 0.0, z, 0.2, y * 0.5, 0.2), part(Shape::Taper(0.7), x, y * 0.5, z, 0.2, y * 0.5, 0.2)]);
    }
    let mut k = keys(1.25, y + 0.12, d * 0.5 - 0.03, 0.15);
    k.push(fallboard(1.28, y + 0.12, d * 0.5 - 0.03, 0.17, 90.0));
    k.iter_mut().for_each(|q| q.offset[0] -= 0.25);
    p.extend(k);
    p.extend([bx(0.0, 0.08, 0.1, 0.16, y - 0.08, 0.05), bx(0.0, 0.05, 0.16, 0.04, 0.015, 0.12).c([196, 160, 84])]);
    add("Square grand piano (period)", tim, [104, 54, 38], p);

    // Electric.
    let slab = |y: f32| {
        let mut p = vec![bx(0.0, y, 0.0, 1.32, 0.1, 0.32), bx(0.0, y + 0.1, -0.1, 1.2, 0.012, 0.09).c([50, 54, 62]), bx(0.3, y + 0.112, -0.1, 0.2, 0.004, 0.05).c([90, 170, 220])];
        for i in 0..5 {
            p.push(cyl(-0.45 + i as f32 * 0.07, y + 0.11, -0.1, 0.025, 0.015, 0.025).c([150, 152, 160]));
        }
        p.extend(keys(1.2, y + 0.115, 0.15, 0.14));
        p
    };
    add("Stage keyboard (no stand)", Material::Metal, BLACK, slab(0.0));
    let mut p = slab(0.78);
    for s in [-1.0f32, 1.0] {
        p.push(part(Shape::Slant(0.06), 0.0, 0.0, s * 0.1, 0.04, 0.78, 0.9).r(s * 90.0).c(IRON));
        p.push(bx(s * 0.45, 0.0, 0.0, 0.04, 0.03, 0.4).c(IRON));
    }
    p.push(bx(0.1, 0.0, 0.25, 0.08, 0.03, 0.16).c(IRON));
    add("Stage keyboard on a stand", Material::Metal, BLACK, p);
    let mut p = vec![bx(0.0, 0.0, -0.17, 1.38, 0.64, 0.03), bx(0.0, 0.64, 0.0, 1.38, 0.1, 0.4), bx(0.0, 0.16, -0.1, 1.3, 0.05, 0.04)];
    for s in [-1.0, 1.0] {
        p.push(bx(s * 0.67, 0.0, 0.0, 0.04, 0.64, 0.38));
    }
    p.extend(keys(1.22, 0.75, 0.18, 0.14));
    p.push(fallboard(1.3, 0.75, 0.18, 0.3, 90.0));
    p.extend(pedals(-0.02, 3));
    add("Digital piano", pw, BLACK, p);

    let mut p = Vec::new();
    p.extend([bx(0.0, 0.0, -0.08, 0.5, 0.55, 0.14), bx(0.0, 0.55, -0.08, 0.53, 0.02, 0.17), bx(0.0, 0.24, 0.08, 0.5, 0.05, 0.2)]);
    for s in [-1.0, 1.0] {
        p.push(bx(s * 0.23, 0.0, 0.14, 0.03, 0.24, 0.03));
    }
    p.extend(keys(0.42, 0.31, 0.17, 0.11));
    add("Toy piano", pw, [170, 44, 48], p);

    let mut p: Vec<Part> = [45.0f32, 135.0, 225.0, 315.0].iter().map(|a| { let (s, c) = a.to_radians().sin_cos(); part(Shape::Taper(0.7), s * 0.15, 0.0, c * 0.15, 0.06, 0.2, 0.06) }).collect();
    p.extend([cyl(0.0, 0.18, 0.0, 0.3, 0.04, 0.3), cyl(0.0, 0.22, 0.0, 0.05, 0.22, 0.05), cyl(0.0, 0.44, 0.0, 0.36, 0.03, 0.36), cyl(0.0, 0.47, 0.0, 0.34, 0.05, 0.34).c([70, 30, 34]).m(Material::Fabric)]);
    add("Round piano stool", tim, [104, 54, 38], p);
    v.extend(fittings());
    // Built from their recipes, so the lid (closed, half stick, full stick) and the bench can be
    // changed in the Inspector.
    for (name, word) in [("Baby grand piano (5 ft)", "baby grand piano"), ("Concert grand piano (9 ft)", "concert grand piano")] {
        use stagecraft_objectgen as gen;
        let i = gen::lexicon::find(word).unwrap_or(0);
        let r = gen::Recipe { prompt: String::new(), name: name.into(), units: vec![gen::Unit::of_term(i)], spot: None, mirror: [false; 3] };
        v.push(LibItem { category: CAT.into(), ..crate::textobj::item(&r) });
    }
    v
}

// ------------------------------------------------------------------ chandeliers and sconces

/// Hangs up (a chandelier), or goes on a wall.
pub fn is_chandelier(name: &str) -> bool {
    name.contains("handelier")
}
pub fn is_sconce(name: &str) -> bool {
    name.to_lowercase().contains("sconce")
}

fn bulb(mut p: Part) -> Part {
    p.glow = 1.0;
    p.c(WARM).m(Material::Fabric)
}
/// A candle with a flame, standing at a point.
fn candle(x: f32, y: f32, z: f32) -> Vec<Part> {
    vec![cyl(x, y, z, 0.07, 0.015, 0.07), cyl(x, y + 0.015, z, 0.026, 0.1, 0.026).c(IVORY), bulb(part(Shape::Cone, x, y + 0.115, z, 0.03, 0.06, 0.03))]
}
fn ring(n: usize, r: f32, y: f32) -> Vec<Part> {
    (0..n)
        .flat_map(|i| {
            let a = i as f32 / n as f32 * 360.0;
            let (s, c) = a.to_radians().sin_cos();
            let mut v = candle(s * r, y, c * r);
            v.push(bx(s * r * 0.5, y - 0.05, c * r * 0.5, 0.022, 0.03, r).r(a));
            v.push(bx(s * r, y - 0.05, c * r, 0.02, 0.06, 0.02));
            v
        })
        .collect()
}

fn fittings() -> Vec<LibItem> {
    let metal = Material::Metal;
    let gilt = [196, 160, 84];
    let mut v = Vec::new();
    let mut add = |name: &str, c: [u8; 3], parts: Vec<Part>| {
        let mut it = fixed(name, super::props::HAND, metal, c, parts);
        it.practical = Some(Practical { kind: PracticalKind::Lamp, on: 1.0 });
        v.push(it);
    };
    let mut p = ring(8, 0.4, 0.2);
    p.extend([sph(0.0, 0.0, 0.0, 0.1, 0.1, 0.1), part(Shape::Taper(0.5), 0.0, 0.08, 0.0, 0.14, 0.2, 0.14), part(Shape::Taper(2.0), 0.0, 0.28, 0.0, 0.12, 0.16, 0.12), cyl(0.0, 0.44, 0.0, 0.02, 0.6, 0.02)]);
    add("Chandelier (brass, 8 candles)", gilt, p);
    let mut p = ring(10, 0.5, 0.3);
    p.extend(ring(5, 0.24, 0.6));
    p.push(cyl(0.0, 0.3, 0.0, 0.025, 1.0, 0.025));
    for i in 0..20 {
        let (s, c) = (i as f32 * 0.314).sin_cos();
        let r = if i % 2 == 0 { 0.42 } else { 0.2 };
        let mut d = sph(s * r, if i % 2 == 0 { 0.1 } else { 0.42 }, c * r, 0.035, 0.07, 0.035).c([222, 234, 242]);
        d.shine = Some(0.8);
        p.push(d.m(Material::Glass));
    }
    p.push(sph(0.0, 0.0, 0.0, 0.16, 0.2, 0.16).c([222, 234, 242]).m(Material::Glass));
    add("Chandelier (crystal, two tiers)", gilt, p);
    let mut p = vec![part(Shape::Arc(0.84, 360.0), 0.0, 0.1, 0.0, 1.1, 0.06, 1.1).c([92, 60, 38]).m(Material::Timber), bx(0.0, 0.11, 0.0, 1.0, 0.04, 0.05).c([92, 60, 38]), bx(0.0, 0.11, 0.0, 0.05, 0.04, 1.0).c([92, 60, 38]), cyl(0.0, 0.15, 0.0, 0.02, 0.8, 0.02)];
    for i in 0..6 {
        let (s, c) = (i as f32 * 1.047).sin_cos();
        p.extend(candle(s * 0.5, 0.16, c * 0.5));
    }
    add("Chandelier (wagon wheel)", IRON, p);

    let plate = |w: f32, h: f32| bx(0.0, 0.0, 0.01, w, h, 0.02);
    let arm = |x: f32, y: f32| bx(x, y, 0.08, 0.02, 0.02, 0.14);
    let mut p = vec![plate(0.1, 0.26), arm(0.0, 0.1)];
    p.extend(candle(0.0, 0.12, 0.14));
    add("Wall sconce (candle)", gilt, p);
    let mut p = vec![plate(0.16, 0.28), arm(-0.1, 0.1), arm(0.1, 0.1), bx(0.0, 0.1, 0.03, 0.22, 0.02, 0.02)];
    p.extend(candle(-0.1, 0.12, 0.14));
    p.extend(candle(0.1, 0.12, 0.14));
    add("Wall sconce (double candle)", gilt, p);
    add("Wall sconce (shaded)", gilt, vec![plate(0.12, 0.2), arm(0.0, 0.08), bulb(part(Shape::Taper(0.6), 0.0, 0.08, 0.13, 0.18, 0.18, 0.18))]);
    add("Wall sconce (gas lamp)", IRON, vec![plate(0.1, 0.22), arm(0.0, 0.04), cyl(0.0, 0.06, 0.14, 0.06, 0.04, 0.06), bulb(part(Shape::Taper(1.4), 0.0, 0.1, 0.14, 0.14, 0.16, 0.14).m(Material::Glass)), part(Shape::Cone, 0.0, 0.26, 0.14, 0.16, 0.06, 0.16)]);
    add("Wall sconce (flaming torch)", IRON, vec![plate(0.08, 0.3), arm(0.0, 0.12), part(Shape::Taper(1.8), 0.0, 0.0, 0.14, 0.09, 0.36, 0.09).c([92, 60, 38]), bulb(part(Shape::Cone, 0.0, 0.36, 0.14, 0.13, 0.24, 0.13)).c([255, 150, 60])]);
    v
}
