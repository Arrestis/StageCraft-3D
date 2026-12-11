// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Props: set dressing (rugs, pictures, clocks…) and hand and practical props. Practicals
//! (lamps, telephones, bells) can be switched on by hand or by a cue.

use super::*;

pub const DRESSING: &str = "Set dressing";
pub const HAND: &str = "Hand & practical props";

const GILT: [u8; 3] = [196, 160, 84];
const STEEL: [u8; 3] = [186, 190, 198];
const LEATHER: [u8; 3] = [112, 70, 42];
const PAPER: [u8; 3] = [236, 226, 200];
const CHINA: [u8; 3] = [236, 236, 232];
const INK: [u8; 3] = [26, 26, 30];
const WARM: [u8; 3] = [255, 214, 150];

fn lit(mut p: Part) -> Part {
    p.glow = 1.0;
    p.c(WARM)
}
fn rug(w: f32, d: f32, c: [u8; 3]) -> Vec<Part> {
    let mut v = vec![bx(0.0, 0.0, 0.0, w, 0.012, d).c(c), bx(0.0, 0.012, 0.0, w * 0.88, 0.003, d * 0.86).c(PAPER), bx(0.0, 0.015, 0.0, w * 0.83, 0.003, d * 0.8).c(c)];
    let mut p = bx(0.0, 0.018, 0.0, w * 0.6, 0.003, d * 0.5).c(c.map(|x| x.saturating_add(40)));
    p.pattern = TexturePattern::Damask;
    v.push(p);
    for s in [-1.0, 1.0] {
        v.push(bx(s * (w * 0.5 + 0.03), 0.0, 0.0, 0.06, 0.006, d * 0.96).c(PAPER));
    }
    v
}
/// A frame hung with its middle at eye height.
fn framed(w: f32, h: f32, c: [u8; 3], glass: bool) -> Vec<Part> {
    let (y, t) = (1.6 - h * 0.5, 0.06);
    let mut inside = bx(0.0, y, 0.0, w, h, 0.02).c(c);
    if glass {
        inside = inside.m(Material::Glass);
    }
    let mut v = vec![inside];
    for s in [-1.0, 1.0] {
        v.push(bx(s * (w + t) * 0.5, y - t, 0.01, t, h + 2.0 * t, 0.04).c(GILT));
        v.push(bx(0.0, if s < 0.0 { y - t } else { y + h }, 0.01, w, t, 0.04).c(GILT));
    }
    if !glass {
        v.push(bx(0.0, y + h * 0.08, 0.012, w * 0.9, h * 0.34, 0.006).c([96, 118, 72]));
        v.push(bx(w * 0.1, y + h * 0.36, 0.013, w * 0.4, h * 0.2, 0.006).c([74, 92, 110]));
    }
    v
}
fn face(y: f32, z: f32, s: f32) -> Vec<Part> {
    vec![
        part(Shape::Roll, 0.0, y, z, 0.03, s, s).r(90.0).c([92, 60, 38]),
        part(Shape::Roll, 0.0, y + s * 0.06, z + 0.006, 0.03, s * 0.88, s * 0.88).r(90.0).c(PAPER),
        bx(0.0, y + s * 0.5, z + 0.024, s * 0.04, s * 0.34, 0.006).c(INK),
        bx(s * 0.12, y + s * 0.48, z + 0.024, s * 0.24, s * 0.04, 0.006).c(INK),
    ]
}
fn lathe(pts: &[(f32, f32)], c: [u8; 3], m: Material) -> Vec<Part> {
    pts.windows(2)
        .map(|p| {
            let (a, b) = (p[0], p[1]);
            let r = a.0.max(b.0);
            part(Shape::Taper((b.0 / a.0.max(0.002)).clamp(0.02, 20.0)), 0.0, a.1, 0.0, 2.0 * r, b.1 - a.1, 2.0 * r).c(c).m(m)
        })
        .collect()
}
fn at(mut v: Vec<Part>, x: f32, y: f32, z: f32) -> Vec<Part> {
    for p in &mut v {
        p.offset = [p.offset[0] + x, p.offset[1] + y, p.offset[2] + z];
    }
    v
}
fn teapot() -> Vec<Part> {
    let mut v = lathe(&[(0.05, 0.0), (0.085, 0.05), (0.08, 0.1), (0.04, 0.13)], CHINA, Material::Stone);
    v.extend([sph(0.0, 0.13, 0.0, 0.03, 0.03, 0.03).c(CHINA), part(Shape::Limb(0.6, 0.3), 0.11, 0.05, 0.0, 0.1, 0.07, 0.025).c(CHINA), bx(-0.1, 0.04, 0.0, 0.03, 0.07, 0.015).c(CHINA)]);
    v
}
fn cup(x: f32, z: f32) -> Vec<Part> {
    let mut v = lathe(&[(0.07, 0.0), (0.075, 0.01)], CHINA, Material::Stone);
    v.extend(at(lathe(&[(0.022, 0.0), (0.042, 0.055)], CHINA, Material::Stone), 0.0, 0.01, 0.0));
    at(v, x, 0.0, z)
}
fn book(x: f32, y: f32, z: f32, c: [u8; 3], turn: f32) -> Vec<Part> {
    vec![bx(x, y, z, 0.16, 0.035, 0.23).c(c).r(turn), bx(x + 0.004, y + 0.005, z, 0.156, 0.025, 0.222).c(PAPER).r(turn)]
}
/// A blade lying flat, pointing to the audience's right.
fn blade(len: f32, w: f32, grip: f32) -> Vec<Part> {
    vec![bx(len * 0.5, 0.01, 0.0, len, 0.008, w).c(STEEL).m(Material::Metal), bx(0.0, 0.0, 0.0, 0.025, 0.03, w * 5.0).c(GILT).m(Material::Metal), part(Shape::Roll, -grip * 0.5, 0.0, 0.0, grip, 0.03, 0.03).c(LEATHER), sph(-grip, -0.005, 0.0, 0.04, 0.04, 0.04).c(GILT).m(Material::Metal)]
}
fn case(w: f32, h: f32, d: f32, c: [u8; 3]) -> Vec<Part> {
    let dark = c.map(|x| x.saturating_sub(30));
    let mut v = vec![bx(0.0, 0.0, 0.0, w, h * 0.7, d).c(c)];
    v.push(lid(bx(0.0, h * 0.7, 0.0, w, h * 0.3, d).c(c), 0.0, 100.0, "Lid"));
    for s in [-1.0, 1.0] {
        for k in [-1.0, 1.0] {
            v.push(bx(s * (w * 0.5 - 0.02), 0.0, k * (d * 0.5 - 0.02), 0.05, h * 0.7, 0.05).c(dark));
        }
        v.push(bx(s * w * 0.28, h * 0.6, d * 0.5, 0.04, 0.06, 0.015).c(GILT).m(Material::Metal));
    }
    v.push(bx(0.0, h * 0.45, d * 0.5 + 0.015, w * 0.2, 0.025, 0.03).c(dark));
    v
}

pub fn items() -> Vec<LibItem> {
    let (fab, tim, metal, pw) = (Material::Fabric, Material::Timber, Material::Metal, Material::PaintedWood);
    let mut v = Vec::new();

    // ---------- Set dressing ----------
    let mut add = |name: &str, m: Material, c: [u8; 3], parts: Vec<Part>| v.push(fixed(name, DRESSING, m, c, parts));
    add("Rug 2 x 1.4 m", fab, [124, 40, 44], rug(2.0, 1.4, [124, 40, 44]));
    add("Large rug 3 x 2 m", fab, [48, 62, 96], rug(3.0, 2.0, [48, 62, 96]));
    add("Hall runner", fab, [112, 52, 40], rug(3.0, 0.75, [112, 52, 40]));
    add("Round rug", fab, [92, 104, 84], vec![cyl(0.0, 0.0, 0.0, 1.8, 0.012, 1.8), cyl(0.0, 0.012, 0.0, 1.5, 0.003, 1.5).c(PAPER), cyl(0.0, 0.015, 0.0, 1.35, 0.003, 1.35)]);
    add("Framed painting", pw, GILT, framed(0.9, 0.65, [150, 176, 196], false));
    add("Portrait", pw, GILT, {
        let mut p = framed(0.55, 0.75, [64, 52, 46], false);
        p.truncate(5);
        p.extend([sph(0.0, 1.62, 0.02, 0.16, 0.2, 0.03).c([222, 184, 156]), part(Shape::Taper(0.5), 0.0, 1.3, 0.015, 0.34, 0.32, 0.02).c([54, 44, 70])]);
        p
    });
    add("Wall mirror", pw, GILT, framed(0.6, 0.9, [196, 212, 220], true));
    add("Full-length mirror", tim, [92, 60, 38], {
        let mut p = vec![bx(0.0, 0.2, 0.0, 0.5, 1.4, 0.03).c([196, 212, 220]).m(Material::Glass)];
        for s in [-1.0, 1.0] {
            p.extend([bx(s * 0.3, 0.0, 0.0, 0.06, 1.75, 0.06), bx(s * 0.3, 0.0, 0.0, 0.07, 0.06, 0.5)]);
        }
        p.extend([bx(0.0, 1.6, 0.0, 0.54, 0.05, 0.05), bx(0.0, 0.15, 0.0, 0.54, 0.05, 0.05)]);
        p
    });
    add("Wall clock", tim, [92, 60, 38], face(1.8, 0.0, 0.34));
    add("Grandfather clock", tim, [104, 60, 38], {
        let mut p = vec![bx(0.0, 0.0, 0.0, 0.5, 0.35, 0.3), bx(0.0, 0.35, 0.0, 0.36, 1.05, 0.24), bx(0.0, 1.4, 0.0, 0.5, 0.5, 0.3), part(Shape::Gable, 0.0, 1.9, 0.0, 0.54, 0.16, 0.3), bx(0.0, 0.5, 0.121, 0.22, 0.8, 0.01).c(INK), part(Shape::Roll, 0.0, 0.62, 0.13, 0.015, 0.12, 0.12).r(90.0).c(GILT).m(Material::Metal), bx(0.0, 0.72, 0.13, 0.012, 0.5, 0.01).c(GILT)];
        p.extend(face(1.46, 0.15, 0.38));
        p
    });
    add("Mantel clock", tim, [104, 60, 38], {
        let mut p = vec![bx(0.0, 0.0, 0.0, 0.36, 0.05, 0.16), bx(0.0, 0.05, 0.0, 0.28, 0.2, 0.13), part(Shape::Vault(0.0), 0.0, 0.25, 0.0, 0.28, 0.1, 0.13)];
        p.extend(face(0.08, 0.06, 0.18));
        p
    });
    add("Vase of flowers", Material::Stone, [70, 104, 140], {
        let mut p = lathe(&[(0.05, 0.0), (0.09, 0.1), (0.05, 0.2), (0.065, 0.24)], [70, 104, 140], Material::Stone);
        p.push(part(Shape::Blades(18, 0.5), 0.0, 0.2, 0.0, 0.36, 0.3, 0.36).c([78, 122, 58]).m(Material::Foliage));
        for (i, c) in [[200, 60, 70], [226, 180, 70], [214, 120, 160], [236, 232, 224], [200, 60, 70]].into_iter().enumerate() {
            let (s, k) = (i as f32 * 1.26).sin_cos();
            p.push(sph(s * 0.12, 0.4 + 0.03 * (i % 3) as f32, k * 0.12, 0.09, 0.07, 0.09).c(c));
        }
        p
    });
    add("Hat stand", tim, [92, 60, 38], {
        let mut p = vec![cyl(0.0, 0.0, 0.0, 0.45, 0.04, 0.45), cyl(0.0, 0.04, 0.0, 0.05, 1.7, 0.05)];
        for i in 0..4 {
            p.push(part(Shape::Slant(0.2), 0.0, 1.5, 0.1, 0.03, 0.15, 0.2).r(i as f32 * 90.0));
        }
        p
    });
    add("Wall tapestry", fab, [112, 46, 52], vec![bx(0.0, 0.6, 0.0, 1.4, 1.9, 0.02), bx(0.0, 0.75, 0.012, 1.1, 1.6, 0.01).c([162, 132, 80]), part(Shape::Roll, 0.0, 2.48, 0.0, 1.6, 0.04, 0.04).c([92, 60, 38])]);
    v.push(from_word("Potted plant", DRESSING, "potted plant"));
    v.push(from_word("Tall fern", DRESSING, "fern"));
    v.push(from_word("Window drapes", DRESSING, "curtain"));
    v.push(from_word("Garden urn", DRESSING, "urn"));

    // ---------- Hand and practical props ----------
    let mut add = |name: &str, m: Material, c: [u8; 3], parts: Vec<Part>, kind: Option<PracticalKind>| {
        let mut it = fixed(name, HAND, m, c, parts);
        it.practical = kind.map(|kind| Practical { kind, on: if kind == PracticalKind::Lamp { 1.0 } else { 0.0 } });
        v.push(it);
    };
    let (lamp, rings) = (Some(PracticalKind::Lamp), Some(PracticalKind::Rings));
    add("Table lamp", metal, GILT, vec![cyl(0.0, 0.0, 0.0, 0.16, 0.03, 0.16), cyl(0.0, 0.03, 0.0, 0.03, 0.3, 0.03), lit(part(Shape::Taper(0.55), 0.0, 0.28, 0.0, 0.32, 0.22, 0.32).m(fab))], lamp);
    add("Banker's lamp", metal, GILT, vec![cyl(0.0, 0.0, 0.0, 0.18, 0.03, 0.18), cyl(0.0, 0.03, 0.0, 0.025, 0.3, 0.025), part(Shape::Vault(0.8), 0.0, 0.32, 0.0, 0.16, 0.1, 0.3).r(90.0).c([40, 110, 70]), lit(part(Shape::Roll, 0.0, 0.33, 0.0, 0.2, 0.03, 0.03))], lamp);
    add("Oil lantern", metal, [60, 60, 66], vec![cyl(0.0, 0.0, 0.0, 0.16, 0.06, 0.16), lit(cyl(0.0, 0.06, 0.0, 0.1, 0.15, 0.1).m(Material::Glass)), part(Shape::Taper(0.4), 0.0, 0.21, 0.0, 0.16, 0.06, 0.16), part(Shape::Arc(0.9, 180.0), 0.0, 0.27, 0.0, 0.16, 0.01, 0.08)], lamp);
    add("Candlestick", metal, GILT, {
        let mut p = lathe(&[(0.06, 0.0), (0.02, 0.03), (0.015, 0.2), (0.03, 0.22)], GILT, metal);
        p.extend([cyl(0.0, 0.22, 0.0, 0.025, 0.16, 0.025).c(PAPER), lit(part(Shape::Cone, 0.0, 0.38, 0.0, 0.016, 0.04, 0.016))]);
        p
    }, lamp);
    add("Telephone (vintage)", pw, INK, vec![part(Shape::Taper(0.55), 0.0, 0.0, 0.0, 0.2, 0.12, 0.2), part(Shape::Roll, 0.0, 0.13, 0.0, 0.2, 0.035, 0.035), sph(-0.1, 0.11, 0.0, 0.06, 0.06, 0.06), sph(0.1, 0.11, 0.0, 0.06, 0.06, 0.06), lit(cyl(0.0, 0.07, 0.07, 0.09, 0.02, 0.06))], rings);
    add("Hand bell", metal, GILT, {
        let mut p = lathe(&[(0.055, 0.0), (0.035, 0.06), (0.012, 0.085)], GILT, metal);
        p.push(cyl(0.0, 0.085, 0.0, 0.022, 0.09, 0.022).c([92, 60, 38]));
        p.push(lit(sph(0.0, 0.0, 0.0, 0.03, 0.03, 0.03)));
        p
    }, rings);
    add("Doorbell", metal, GILT, vec![bx(0.0, 1.2, 0.0, 0.08, 0.14, 0.02), lit(cyl(0.0, 1.25, 0.02, 0.035, 0.035, 0.035))], rings);
    add("Suitcase", pw, LEATHER, case(0.65, 0.2, 0.45, LEATHER), None);
    add("Steamer trunk", pw, [70, 54, 46], case(0.95, 0.58, 0.52, [84, 62, 46]), None);
    add("Doctor's bag", pw, INK, case(0.42, 0.28, 0.22, [48, 38, 34]), None);
    add("Teapot", Material::Stone, CHINA, teapot(), None);
    add("Tea tray", metal, STEEL, {
        let mut p = vec![bx(0.0, 0.0, 0.0, 0.5, 0.015, 0.34)];
        p.extend(at(teapot(), -0.1, 0.015, -0.05));
        p.extend(at(cup(0.12, 0.06), 0.0, 0.015, 0.0));
        p.extend(at(cup(0.12, -0.1), 0.0, 0.015, 0.0));
        p
    }, None);
    add("Place setting", Material::Stone, CHINA, {
        let mut p = lathe(&[(0.09, 0.0), (0.13, 0.015)], CHINA, Material::Stone);
        p.extend([bx(-0.18, 0.0, 0.0, 0.02, 0.005, 0.2).c(STEEL).m(metal), bx(0.18, 0.0, 0.0, 0.02, 0.005, 0.22).c(STEEL).m(metal)]);
        p.extend(at(lathe(&[(0.03, 0.0), (0.005, 0.01), (0.005, 0.09), (0.035, 0.11), (0.03, 0.18)], [190, 210, 220], Material::Glass), 0.14, 0.0, -0.14));
        p
    }, None);
    add("Wine bottle", Material::Glass, [40, 70, 50], lathe(&[(0.038, 0.0), (0.038, 0.2), (0.014, 0.24), (0.014, 0.31)], [40, 70, 50], Material::Glass), None);
    add("Book", pw, [112, 40, 44], book(0.0, 0.0, 0.0, [112, 40, 44], 0.0), None);
    add("Stack of books", pw, [60, 72, 104], {
        let mut p = Vec::new();
        for (i, c) in [[112, 40, 44], [60, 72, 104], [84, 96, 62], [150, 116, 62]].into_iter().enumerate() {
            p.extend(book(0.0, i as f32 * 0.036, 0.0, c, i as f32 * 13.0 - 18.0));
        }
        p
    }, None);
    add("Scroll", fab, PAPER, vec![part(Shape::Roll, 0.0, 0.0, 0.0, 0.34, 0.05, 0.05), part(Shape::Roll, -0.2, 0.01, 0.0, 0.06, 0.025, 0.025).c(LEATHER), part(Shape::Roll, 0.2, 0.01, 0.0, 0.06, 0.025, 0.025).c(LEATHER), part(Shape::Roll, 0.0, -0.003, 0.0, 0.03, 0.058, 0.058).c([150, 40, 44])], None);
    add("Letter", fab, PAPER, vec![bx(0.0, 0.0, 0.0, 0.22, 0.003, 0.12), part(Shape::Cylinder, 0.0, 0.003, 0.0, 0.03, 0.004, 0.03).c([150, 40, 44])], None);
    add("Newspaper", fab, PAPER, vec![bx(0.0, 0.0, 0.0, 0.3, 0.01, 0.4), bx(0.0, 0.01, -0.14, 0.26, 0.001, 0.06).c(INK), bx(-0.07, 0.01, 0.05, 0.1, 0.001, 0.2).c([120, 118, 110]), bx(0.07, 0.01, 0.05, 0.1, 0.001, 0.2).c([120, 118, 110])], None);
    add("Walking stick", tim, [92, 60, 38], vec![cyl(0.0, 0.0, 0.0, 0.025, 0.88, 0.025), part(Shape::Roll, 0.04, 0.87, 0.0, 0.13, 0.03, 0.03).c(GILT)], None);
    add("Umbrella (closed)", fab, INK, vec![part(Shape::Taper(3.0), 0.0, 0.05, 0.0, 0.09, 0.6, 0.09), cyl(0.0, 0.0, 0.0, 0.015, 0.85, 0.015).c(STEEL), part(Shape::Roll, 0.04, 0.84, 0.0, 0.1, 0.025, 0.025).c([92, 60, 38])], None);
    add("Umbrella (open)", fab, [130, 40, 48], vec![part(Shape::Cone, 0.0, 0.75, 0.0, 1.1, 0.24, 1.1), cyl(0.0, 0.0, 0.0, 0.018, 1.0, 0.018).c(STEEL)], None);
    add("Sword", metal, STEEL, blade(0.8, 0.04, 0.14), None);
    add("Rapier", metal, STEEL, {
        let mut p = blade(1.0, 0.018, 0.12);
        p.push(sph(0.0, -0.02, 0.0, 0.07, 0.1, 0.12).c(GILT).m(metal));
        p
    }, None);
    add("Dagger", metal, STEEL, blade(0.24, 0.03, 0.1), None);
    add("Stage pistol (flintlock)", tim, [92, 60, 38], vec![part(Shape::Roll, 0.1, 0.06, 0.0, 0.3, 0.025, 0.025).c(STEEL).m(metal), bx(0.0, 0.045, 0.0, 0.22, 0.03, 0.03), part(Shape::Slant(0.4), -0.12, 0.0, 0.0, 0.03, 0.08, 0.08).r(90.0), bx(-0.03, 0.08, 0.0, 0.03, 0.025, 0.012).c(STEEL)], None);
    add("Stage musket", tim, [92, 60, 38], vec![part(Shape::Roll, 0.2, 0.05, 0.0, 1.1, 0.025, 0.025).c(STEEL).m(metal), bx(0.05, 0.03, 0.0, 0.8, 0.035, 0.04), part(Shape::Bevel(0.7, 0.9), -0.5, 0.0, 0.0, 0.4, 0.09, 0.045)], None);
    add("Shield", metal, [124, 44, 48], vec![part(Shape::Roll, 0.0, 0.0, 0.0, 0.03, 0.6, 0.6).r(90.0), part(Shape::Roll, 0.0, 0.2, 0.015, 0.04, 0.2, 0.2).r(90.0).c(GILT)], None);
    add("Spear", tim, [112, 76, 50], vec![cyl(0.0, 0.0, 0.0, 0.03, 1.9, 0.03), part(Shape::Hip(0.0), 0.0, 1.9, 0.0, 0.07, 0.25, 0.02).c(STEEL).m(metal)], None);
    add("Battle axe", tim, [112, 76, 50], vec![cyl(0.0, 0.0, 0.0, 0.03, 0.9, 0.03), part(Shape::Bevel(0.4, 1.0), 0.08, 0.7, 0.0, 0.16, 0.2, 0.02).c(STEEL).m(metal)], None);
    v
}
