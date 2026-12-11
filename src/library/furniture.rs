// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! More furniture: pianos, cabinets, tables and seats, with drawers, doors and lids that move.

use super::*;

const CAT: &str = "Furniture";
const BLACK: [u8; 3] = [24, 24, 28];
const IVORY: [u8; 3] = [240, 236, 224];
const MAHOGANY: [u8; 3] = [104, 54, 38];
const OAK: [u8; 3] = [146, 104, 64];

fn legs(w: f32, d: f32, h: f32, t: f32) -> Vec<Part> {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b): (f32, f32)| bx(a * (w - t) * 0.5, 0.0, b * (d - t) * 0.5, t, h, t)).into()
}
/// A drawer with its handle: front face at `z`.
pub(super) fn drawer(x: f32, y: f32, z: f32, w: f32, h: f32, deep: f32, label: &str) -> Vec<Part> {
    let mut v = vec![
        bx(x, y, z + 0.008, w, h, 0.016),
        bx(x, y + h * 0.45, z + 0.028, 0.1f32.min(w * 0.4), 0.015, 0.03).c(BRASS).m(Material::Metal),
        bx(x, y + 0.01, z - deep * 0.5, w - 0.03, 0.01, deep).c(OAK),
        bx(x - w * 0.5 + 0.02, y + 0.01, z - deep * 0.5, 0.01, h * 0.6, deep).c(OAK),
        bx(x + w * 0.5 - 0.02, y + 0.01, z - deep * 0.5, 0.01, h * 0.6, deep).c(OAK),
    ];
    for p in &mut v {
        p.hinge = Some(Hinge { side: 0, open_deg: 0.0, outwards: true, max_deg: 100.0, label: label.into(), pivot: None, slide: deep * 0.85 });
    }
    v
}
/// A pair of cupboard doors across `w`.
fn doors(x: f32, y: f32, z: f32, w: f32, h: f32) -> Vec<Part> {
    let mut v = Vec::new();
    for (s, label) in [(-1.0f32, "Left door"), (1.0, "Right door")] {
        let lw = w * 0.5 - 0.004;
        let c = x + s * w * 0.25;
        let leaf = vec![bx(c, y, z + 0.01, lw, h, 0.02), bx(c, y + h * 0.1, z + 0.022, lw * 0.7, h * 0.8, 0.006), sph(c - s * (lw * 0.5 - 0.05), y + h * 0.5, z + 0.035, 0.03, 0.03, 0.03).c(BRASS)];
        v.extend(hinged(leaf, x + s * w * 0.5, z, s as i8, 0.0, true, 110.0, label));
    }
    v
}

pub fn items() -> Vec<LibItem> {
    let (tim, fab, metal) = (Material::Timber, Material::Fabric, Material::Metal);
    let pw = Material::PaintedWood;
    let mut v = Vec::new();
    let mut add = |name: &str, m: Material, c: [u8; 3], parts: Vec<Part>| v.push(fixed(name, CAT, m, c, parts));

    let mut p = legs(0.76, 0.36, 0.42, 0.05);
    p.push(bx(0.0, 0.42, 0.0, 0.76, 0.06, 0.36));
    p.push(lid(bx(0.0, 0.48, 0.0, 0.76, 0.06, 0.36).c([70, 30, 34]).m(fab), 0.0, 75.0, "Seat lid"));
    add("Piano bench", pw, BLACK, p);
    let mut p = vec![bx(0.0, 0.0, 0.0, 0.5, 0.06, 0.45), bx(0.0, 0.06, 0.0, 0.14, 0.98, 0.14), bx(0.0, 1.0, 0.0, 0.5, 0.08, 0.36)];
    p.push(part(Shape::Slant(0.12), 0.0, 1.06, 0.0, 0.6, 0.18, 0.45));
    p.push(bx(0.0, 1.07, 0.21, 0.6, 0.06, 0.03));
    add("Lectern", tim, MAHOGANY, p);

    let mut p = legs(0.5, 0.42, 0.58, 0.04);
    p.extend([bx(0.0, 0.58, 0.0, 0.54, 0.03, 0.46), bx(0.0, 0.44, -0.01, 0.46, 0.14, 0.36), bx(0.0, 0.16, 0.0, 0.46, 0.02, 0.38)]);
    p.extend(drawer(0.0, 0.45, 0.17, 0.4, 0.12, 0.3, "Drawer"));
    add("Side table", tim, MAHOGANY, p);
    let p = vec![cyl(0.0, 0.0, 0.0, 0.42, 0.03, 0.42), part(Shape::Taper(0.6), 0.0, 0.03, 0.0, 0.1, 0.65, 0.1), cyl(0.0, 0.68, 0.0, 0.6, 0.03, 0.6)];
    add("Round pedestal table", tim, OAK, p);
    let mut p = legs(0.36, 0.36, 0.72, 0.035);
    p.extend([cyl(0.0, 0.72, 0.0, 0.36, 0.06, 0.36).c([110, 40, 40]).m(fab), bx(0.0, 0.25, 0.0, 0.32, 0.025, 0.025), bx(0.0, 0.25, 0.0, 0.025, 0.025, 0.32)]);
    add("Bar stool", tim, OAK, p);
    let mut p: Vec<Part> = [0.0f32, 120.0, 240.0].iter().map(|a| { let (s, c) = a.to_radians().sin_cos(); cyl(s * 0.13, 0.0, c * 0.13, 0.035, 0.42, 0.035) }).collect();
    p.push(cyl(0.0, 0.42, 0.0, 0.34, 0.035, 0.34));
    add("Three-legged stool", tim, OAK, p);
    let mut p = legs(0.5, 0.5, 0.12, 0.05);
    p.push(bx(0.0, 0.12, 0.0, 0.56, 0.26, 0.5).c([92, 58, 70]).m(fab));
    add("Footstool", tim, OAK, p);
    let mut p = legs(1.3, 0.75, 0.14, 0.06);
    p.extend([bx(0.0, 0.14, 0.0, 1.3, 0.24, 0.75), bx(0.0, 0.38, -0.3, 1.3, 0.42, 0.16), bx(-0.6, 0.38, 0.05, 0.12, 0.2, 0.62), bx(0.6, 0.38, 0.05, 0.12, 0.2, 0.62), bx(0.0, 0.38, 0.06, 1.06, 0.1, 0.58)]);
    add("Loveseat (2-seat)", fab, [74, 92, 78], p);
    let mut p = legs(1.8, 0.7, 0.18, 0.06);
    p.extend([bx(0.0, 0.18, 0.0, 1.8, 0.22, 0.7), part(Shape::Slant(0.4), -0.72, 0.4, 0.0, 0.7, 0.4, 0.36).r(90.0), bx(-0.1, 0.4, -0.3, 1.2, 0.26, 0.1)]);
    add("Chaise longue", fab, [120, 48, 60], p);
    let mut p = legs(0.5, 0.48, 0.44, 0.04);
    p.extend([bx(0.0, 0.44, 0.0, 0.52, 0.07, 0.5).c([128, 44, 48]).m(fab), bx(0.0, 0.51, -0.22, 0.5, 0.62, 0.05), bx(0.0, 0.6, -0.19, 0.38, 0.42, 0.03).c([128, 44, 48]).m(fab)]);
    for s in [-1.0, 1.0] {
        p.push(bx(s * 0.25, 0.68, 0.0, 0.05, 0.04, 0.44));
        p.push(bx(s * 0.25, 0.44, 0.2, 0.04, 0.24, 0.04));
    }
    add("Carver chair", tim, MAHOGANY, p);
    let mut p = Vec::new();
    for s in [-1.0, 1.0] {
        p.push(part(Shape::Arc(0.92, 80.0), s * 0.24, 0.0, 0.0, 0.9, 0.04, 0.2).r(90.0));
        p.extend([bx(s * 0.24, 0.04, 0.2, 0.04, 0.6, 0.04), bx(s * 0.24, 0.04, -0.2, 0.04, 1.0, 0.04), bx(s * 0.24, 0.62, 0.0, 0.05, 0.03, 0.46)]);
    }
    p.push(bx(0.0, 0.4, 0.0, 0.48, 0.04, 0.46));
    for x in [-0.16, -0.08, 0.0, 0.08, 0.16] {
        p.push(bx(x, 0.44, -0.2, 0.025, 0.56, 0.025));
    }
    p.push(bx(0.0, 1.0, -0.2, 0.52, 0.07, 0.04));
    add("Rocking chair", tim, OAK, p);
    let mut p = legs(0.42, 0.42, 0.45, 0.03);
    p.extend([bx(0.0, 0.45, 0.0, 0.44, 0.025, 0.44).c([60, 62, 68]), bx(0.0, 0.62, -0.2, 0.44, 0.28, 0.025).c([60, 62, 68]), bx(-0.205, 0.45, -0.2, 0.03, 0.45, 0.03), bx(0.205, 0.45, -0.2, 0.03, 0.45, 0.03)]);
    add("Folding chair", metal, [150, 152, 160], p);

    let mut p = vec![bx(0.0, 0.0, 0.0, 0.94, 0.08, 0.44), bx(0.0, 0.08, 0.0, 1.0, 0.9, 0.46), bx(0.0, 0.98, 0.0, 1.06, 0.03, 0.5)];
    p.extend(doors(0.0, 0.1, 0.23, 0.94, 0.84));
    add("Cabinet", tim, MAHOGANY, p);
    let mut p = vec![bx(0.0, 0.1, 0.0, 1.6, 0.74, 0.46), bx(0.0, 0.84, 0.0, 1.68, 0.03, 0.5), bx(0.0, 0.87, -0.22, 1.5, 0.24, 0.03)];
    p.extend(legs(1.6, 0.46, 0.1, 0.07));
    for (i, x) in [-0.52, 0.0, 0.52].into_iter().enumerate() {
        p.extend(drawer(x, 0.65, 0.23, 0.48, 0.15, 0.36, &format!("Drawer {}", i + 1)));
    }
    p.extend(doors(0.0, 0.13, 0.23, 1.5, 0.48));
    add("Sideboard", tim, MAHOGANY, p);
    let mut p = vec![bx(0.0, 0.08, 0.0, 0.9, 0.92, 0.45), bx(0.0, 1.0, 0.0, 0.96, 0.03, 0.5)];
    p.extend(legs(0.9, 0.45, 0.08, 0.07));
    for i in 0..4 {
        p.extend(drawer(0.0, 0.12 + i as f32 * 0.22, 0.225, 0.84, 0.2, 0.36, &format!("Drawer {}", 4 - i)));
    }
    add("Chest of drawers", tim, OAK, p);
    let mut p = vec![bx(0.0, 0.0, 0.0, 1.2, 0.85, 0.5), bx(0.0, 0.85, 0.0, 1.26, 0.03, 0.54), bx(0.0, 0.88, -0.2, 1.2, 1.1, 0.04), bx(0.0, 1.98, -0.06, 1.28, 0.05, 0.36)];
    for s in [-1.0, 1.0] {
        p.push(bx(s * 0.58, 0.88, -0.08, 0.04, 1.1, 0.28));
    }
    for y in [1.2, 1.55] {
        p.push(bx(0.0, y, -0.08, 1.14, 0.025, 0.26));
        for x in [-0.4, -0.13, 0.14, 0.41] {
            p.push(part(Shape::Roll, x, y + 0.03, -0.14, 0.02, 0.2, 0.2).r(90.0).c(IVORY));
        }
    }
    p.extend(doors(0.0, 0.04, 0.25, 1.14, 0.52));
    p.extend(drawer(-0.29, 0.6, 0.25, 0.54, 0.2, 0.4, "Left drawer"));
    p.extend(drawer(0.29, 0.6, 0.25, 0.54, 0.2, 0.4, "Right drawer"));
    add("Kitchen dresser", tim, OAK, p);
    let mut p = vec![bx(0.0, 0.0, 0.0, 2.4, 1.02, 0.45), bx(0.0, 1.02, 0.05, 2.5, 0.05, 0.62), bx(0.0, 0.0, 0.2, 2.4, 0.12, 0.06)];
    for x in [-0.8, 0.0, 0.8] {
        p.push(bx(x, 0.2, 0.23, 0.66, 0.7, 0.02).c([86, 44, 32]));
    }
    p.push(part(Shape::Roll, 0.0, 0.18, 0.32, 2.4, 0.04, 0.04).c(BRASS).m(metal));
    add("Bar / counter", tim, MAHOGANY, p);
    let mut p = legs(0.9, 1.9, 0.3, 0.07);
    p.extend([bx(0.0, 0.3, 0.0, 0.9, 0.1, 1.9), bx(0.0, 0.4, 0.03, 0.86, 0.16, 1.82).c([226, 220, 206]).m(fab), bx(0.0, 0.5, 0.3, 0.9, 0.08, 1.3).c([78, 96, 128]).m(fab), bx(0.0, 0.54, -0.7, 0.6, 0.1, 0.34).c(IVORY).m(fab), bx(0.0, 0.0, -0.95, 0.9, 1.1, 0.05), bx(0.0, 0.0, 0.95, 0.9, 0.65, 0.05)]);
    add("Single bed", tim, OAK, p);
    v.push(from_word("Fireplace", CAT, "fireplace"));
    v.push(from_word("Wooden bench", CAT, "bench"));
    v.push(from_word("Throne", CAT, "throne"));
    v.push(from_word("Church pew", CAT, "pew"));
    v
}
