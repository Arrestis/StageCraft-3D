// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Words in, objects out.

use stagecraft_objectgen::*;

const HOUSE_BOX: &str = "create a box 1m x 2m with a door in the front and a house style triangular roof";

fn p(s: &str) -> Parsed {
    parse(s, &ParseOptions::default()).unwrap_or_else(|e| panic!("{s}: {e}"))
}
fn r(s: &str) -> Recipe {
    let x = p(s);
    assert!(x.ignored.is_empty(), "{s}: didn't understand {:?}", x.ignored);
    x.recipe
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.002
}
#[track_caller]
fn size(u: &Unit, w: f32, d: f32, h: f32) {
    assert!(near(u.w, w) && near(u.d, d) && near(u.h, h), "{} is {} x {} x {}, not {w} x {d} x {h}", u.label, u.w, u.d, u.h);
}

#[test]
fn the_example_from_the_request() {
    let x = r(HOUSE_BOX);
    assert_eq!(x.units.len(), 1);
    let u = &x.units[0];
    assert_eq!(u.base, Base::Box);
    size(u, 1.0, 2.0, 2.2);
    assert!(u.is_shell());
    assert_eq!(u.openings.len(), 1);
    let o = &u.openings[0];
    assert_eq!((o.kind, o.face), (OpeningKind::Door, Face::Front));
    assert!(o.frame && near(o.x, 0.0) && near(o.sill, 0.0) && o.w < 1.0 && o.h < 2.2);
    let roof = u.roof.as_ref().expect("a roof");
    assert_eq!(roof.kind, RoofKind::Gable);
    assert!(!roof.ridge_across, "the triangle faces the audience");
    assert_eq!(x.name, "Box with door and gable roof");
    assert_eq!(x.prompt, HOUSE_BOX);
    let steps = x.tool_steps(&|m| format!("{m:.2} m"));
    let tools: Vec<&str> = steps.iter().map(|s| s.tool).collect();
    assert_eq!(tools, ["Box", "Push-pull", "Shell", "Cut", "Door", "Roof", "Paint", "Snap"]);
    assert!(steps[0].text.contains("1.00 m × 2.00 m"), "{}", steps[0].text);
}

#[test]
fn metric_footprint_grounded_base_and_triangular_roof_geometry() {
    let x = r(HOUSE_BOX);
    let b = build(&x);
    // The walls are exactly 1 m x 2 m, whatever the roof overhangs.
    let walls: Vec<Block> = b.iter().filter(|k| k.tool == Tool::Box && k.finish.is_none()).cloned().collect();
    let (lo, hi) = bounds(&walls);
    assert!(near(hi[0] - lo[0], 1.0) && near(hi[2] - lo[2], 2.0), "walls are {} x {}", hi[0] - lo[0], hi[2] - lo[2]);
    // Stands on the floor, in the middle of its footprint.
    let (lo, hi) = bounds(&b);
    assert!(near(lo[1], 0.0) && near(lo[0] + hi[0], 0.0) && near(lo[2] + hi[2], 0.0));
    // The triangle: as wide as the box, sitting on the walls, as steep as asked.
    let g = b.iter().find(|k| k.tool == Tool::Gable).expect("a gable");
    assert!(near(g.at[1], 2.2) && near(g.size[0], 1.0) && near(g.size[2], 2.0) && g.rot == 0.0);
    assert!(near(g.size[1], 0.5 * 40f32.to_radians().tan()), "rise {}", g.size[1]);
    // The two slopes: their underside passes through the top corners of the walls.
    let s = b.iter().find(|k| matches!(k.tool, Tool::GableShell(_))).expect("roof slopes");
    let Tool::GableShell(inner) = s.tool else { unreachable!() };
    let half_inside_at_base = s.size[0] * 0.5 * inner;
    let slope = s.size[1] / (s.size[0] * 0.5);
    let half_inside_at_wall_top = half_inside_at_base - (2.2 - s.at[1]) / slope;
    assert!(near(half_inside_at_wall_top, 0.5), "{half_inside_at_wall_top}");
    assert!(near(s.size[2], 2.2), "overhangs 10 cm front and back");
    assert!(hi[1] > 2.6 && hi[1] < 2.9, "about {} m tall", hi[1]);
}

/// Is there anything solid at this point (doors shut, leaves and glass not counted)?
fn solid(b: &[Block], x: f32, y: f32, z: f32) -> bool {
    b.iter().any(|k| {
        if k.tool != Tool::Box || k.swing.is_some() || matches!(k.finish, Some(f) if f.kind == FinishKind::Glass) {
            return false;
        }
        let (s, c) = (-k.rot).to_radians().sin_cos();
        let (dx, dz) = (x - k.at[0], z - k.at[2]);
        let (lx, lz) = (dx * c + dz * s, -dx * s + dz * c);
        lx.abs() < k.size[0] * 0.5 && lz.abs() < k.size[2] * 0.5 && y > k.at[1] && y < k.at[1] + k.size[1]
    })
}

#[test]
fn a_door_is_really_cut_through_the_front_wall() {
    let b = build(&r(HOUSE_BOX));
    let front = 1.0 - 0.025;
    assert!(!solid(&b, 0.0, 1.0, front), "you can walk through the middle of the front");
    assert!(solid(&b, 0.0, 2.15, front), "there is wall over the door");
    assert!(solid(&b, 0.46, 1.0, front) && solid(&b, -0.46, 1.0, front), "and either side of it");
    assert!(solid(&b, 0.0, 1.0, -front), "the back is solid");
    assert!(!solid(&b, 0.0, 1.0, 0.0), "it is hollow");
    // A door leaf on hinges fills the hole.
    let leaf = b.iter().find(|k| k.swing.is_some()).expect("a door");
    assert!(near(leaf.at[2], front) && leaf.size[0] > 0.5 && leaf.size[1] > 1.9);
}

#[test]
fn cuts_land_on_the_side_asked_for() {
    for (word, x, z) in [("front", 0.0, 1.475), ("back", 0.0, -1.475), ("left", -0.975, 0.0), ("right", 0.975, 0.0)] {
        let b = build(&r(&format!("a box 2m x 3m x 2.4m with a doorway in the {word}")));
        assert!(!solid(&b, x, 1.0, z), "doorway missing from the {word}");
        for (other, ox, oz) in [("front", 0.0, 1.475), ("back", 0.0, -1.475), ("left", -0.975, 0.0), ("right", 0.975, 0.0)] {
            if other != word {
                assert!(solid(&b, ox, 1.0, oz), "asked for {word}, but the {other} was cut too");
            }
        }
    }
    // Off-centre cuts, seen from outside.
    let mut x = r("a box 3m x 3m x 2.4m with a doorway on the left");
    x.units[0].openings[0].x = 0.8;
    x.fit();
    let b = build(&x);
    assert!(!solid(&b, -1.475, 1.0, 0.8) && solid(&b, -1.475, 1.0, -0.8), "the left wall's right-hand end is downstage");
}

#[test]
fn open_sides_and_windows() {
    let x = r("a box 2m x 1m x 2.2m with an open front and back");
    assert_eq!(x.units[0].open, vec![Face::Front, Face::Back]);
    let b = build(&x);
    assert!(!solid(&b, 0.5, 1.0, 0.48) && !solid(&b, 0.5, 1.0, -0.48) && solid(&b, 0.98, 1.0, 0.45));
    let x = r("a wall 4m x 3m with a window 1m x 1.2m 90cm off the floor");
    let o = &x.units[0].openings[0];
    assert!(near(o.w, 1.0) && near(o.h, 1.2) && near(o.sill, 0.9), "{o:?}");
    let b = build(&x);
    assert!(!solid(&b, 0.2, 1.2, 0.0) && solid(&b, 0.2, 0.5, 0.0) && solid(&b, 0.2, 2.5, 0.0));
}

#[test]
fn sizes_however_they_are_written() {
    size(&r("a box 2m wide 1m deep 3m high").units[0], 2.0, 1.0, 3.0);
    size(&r("a box 2m wide, 1m deep and 3m high").units[0], 2.0, 1.0, 3.0);
    size(&r("a box, width 2m, depth 1m, height 3m").units[0], 2.0, 1.0, 3.0);
    size(&r("a box 1m x 2m x 3m high").units[0], 1.0, 2.0, 3.0);
    size(&r("a 2m x 1m x 1m box").units[0], 2.0, 1.0, 1.0);
    size(&r("a box 1200 x 600 x 450mm").units[0], 1.2, 0.6, 0.45);
    size(&r("a box 4ft x 8ft x 2ft").units[0], 1.2192, 2.4384, 0.6096);
    size(&r("a cube 18in").units[0], 0.4572, 0.4572, 0.4572);
    size(&r("a wall 4m x 3m").units[0], 4.0, 0.1, 3.0);
    size(&r("a wall 4m x 10cm x 3m").units[0], 4.0, 0.1, 3.0);
    size(&r("a wall 3m long 2.4m tall and 20cm thick").units[0], 3.0, 0.2, 2.4);
    size(&r("a column 40cm x 3m").units[0], 0.4, 0.4, 3.0);
    size(&r("a cylinder 1m diameter and 2m tall").units[0], 1.0, 1.0, 2.0);
    size(&r("a platform 2m x 1m x 50cm").units[0], 2.0, 1.0, 0.5);
    let feet = parse("a flat 4 x 8", &ParseOptions { unit: 0.3048 }).unwrap().recipe;
    assert!(near(feet.units[0].w, 1.2192) && near(feet.units[0].h, 2.4384));
    let t = r("a hollow box 2m x 2m x 2m with wall thickness 12cm");
    assert!(near(t.units[0].wall_t, 0.12));
}

#[test]
fn describing_words_go_with_the_right_thing() {
    let x = r("a red wooden shed 2m x 1.5m with a steep grey roof and a green door");
    let u = &x.units[0];
    assert_eq!(u.finish, Finish { kind: FinishKind::Wood, color: [176, 42, 42] });
    assert_eq!(u.roof.as_ref().unwrap().finish.color, [134, 136, 140]);
    assert!(u.roof.as_ref().unwrap().pitch > 50.0);
    assert_eq!(u.openings.len(), 1, "a shed comes with a door, but only one");
    assert_eq!(u.openings[0].finish.unwrap().color, [70, 128, 72]);
    let x = r("a box 2m x 2m with brick walls and a door 90cm x 2m in the back");
    assert_eq!(x.units[0].finish.kind, FinishKind::Brick);
    let o = &x.units[0].openings[0];
    assert!(o.face == Face::Back && near(o.w, 0.9) && near(o.h, 2.0));
    size(&x.units[0], 2.0, 2.0, 2.2);
    let x = r("a wall 4m x 3m with two windows and a door in the centre");
    assert_eq!(x.units[0].openings.iter().filter(|o| o.kind == OpeningKind::Window).count(), 2);
    let x = r("a house 3m x 3m with no roof");
    assert!(x.units[0].roof.is_none());
    let x = r("a box 2m x 2m with a window in the front wall and a door in the left wall");
    assert_eq!(x.units.len(), 1, "\"the front wall\" isn't another wall");
    assert_eq!(x.units[0].openings.iter().map(|o| o.face).collect::<Vec<_>>(), vec![Face::Front, Face::Left]);
}

#[test]
fn doors_and_windows_share_a_wall() {
    let x = r("a wall 4m x 3m with a door and two windows");
    let os = &x.units[0].openings;
    let mut v: Vec<(f32, f32)> = os.iter().map(|o| (o.x - o.w * 0.5, o.x + o.w * 0.5)).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(v.windows(2).all(|p| p[0].1 < p[1].0), "overlapping: {v:?}");
    assert!(v[0].0 > -2.0 && v[2].1 < 2.0);
    let door = os.iter().find(|o| o.kind == OpeningKind::Door).unwrap();
    assert!(near(door.x, 0.0), "the door goes in the middle");
}

#[test]
fn several_parts_make_one_object() {
    let x = r("a platform 3m x 2m x 0.6m with stairs on the left and a ramp on the right");
    assert_eq!(x.units.iter().map(|u| (u.base, u.place)).collect::<Vec<_>>(), vec![(Base::Platform, Place::Beside), (Base::Stairs, Place::Left), (Base::Ramp, Place::Right)]);
    assert!(near(x.units[1].h, 0.6), "the stairs are as high as the platform");
    let b = build(&x);
    let st = b.iter().find(|k| matches!(k.tool, Tool::Stairs(_))).unwrap();
    assert!(near(st.rot, -90.0) && st.at[0] < -1.5, "they rise towards the platform");
    let x = r("a platform 3m x 3m x 0.4m with columns at the corners");
    let b = build(&x);
    assert!(b.iter().filter(|k| k.tool == Tool::Cylinder && k.size[1] > 1.0).count() == 4);
    let (_, hi) = bounds(&b);
    assert!(near(hi[1], 0.4 + x.units[1].h), "they stand on it");
    let x = r("a wall 4m x 3m with a wall on the left and a wall on the right");
    assert_eq!(x.units.len(), 3);
    let (lo, hi) = bounds(&build(&x));
    assert!(near(hi[0] - lo[0], 4.0), "side walls come forward from the ends, not further out");
    assert!(hi[2] > 1.0);
    let x = r("two stone columns 3m tall");
    assert_eq!((x.units[0].count, x.units[0].finish.kind), (2, FinishKind::Stone));
    let x = r("stairs with 6 steps");
    assert_eq!((x.units.len(), x.units[0].treads), (1, 6));
    let x = r("5 wooden steps 1m wide");
    assert_eq!((x.units[0].treads, x.units[0].count), (5, 1));
}

#[test]
fn every_roof() {
    for (s, kind) in [
        ("triangular roof", RoofKind::Gable),
        ("gable roof", RoofKind::Gable),
        ("house style roof", RoofKind::Gable),
        ("pitched roof", RoofKind::Gable),
        ("hip roof", RoofKind::Hip),
        ("pyramid roof", RoofKind::Pyramid),
        ("flat roof", RoofKind::Flat),
        ("sloped roof", RoofKind::Sloped),
    ] {
        let x = r(&format!("a box 3m x 2m with a {s}"));
        assert_eq!(x.units[0].roof.as_ref().map(|r| r.kind), Some(kind), "{s}");
        let (_, hi) = bounds(&build(&x));
        assert!(hi[1] > x.units[0].h, "{s} sits on top");
        assert!(hi[0] > 1.5, "{s} overhangs");
    }
    let x = r("a cylinder 1.5m diameter and 3m tall with a cone roof");
    assert_eq!(x.units[0].roof.as_ref().unwrap().kind, RoofKind::Cone);
    let x = r("a box 2m x 2m with a gable roof 1m high");
    assert!(near(x.units[0].roof.as_ref().unwrap().pitch, 45.0));
    let x = r("a box 2m x 2m with a roof at 30 degrees and overhang 25cm");
    let rf = x.units[0].roof.as_ref().unwrap();
    assert!(near(rf.pitch, 30.0) && near(rf.overhang, 0.25));
}

#[test]
fn every_example_and_keyword_is_understood() {
    for e in keywords::EXAMPLES {
        let x = r(e);
        assert!(!build(&x).is_empty(), "{e}");
    }
    let mut n = 0;
    for k in keywords::all() {
        let x = p(k.example);
        assert!(x.ignored.is_empty(), "'{}' in \"{}\": didn't understand {:?}", k.word, k.example, x.ignored);
        assert!(!build(&x.recipe).is_empty(), "{}", k.example);
        // Clicking a keyword on the end of a prompt must never break it.
        let x = p(&format!("a box 1m x 2m x 2.4m, {}", k.insert));
        assert!(x.ignored.is_empty(), "inserting '{}': didn't understand {:?}", k.insert, x.ignored);
        n += 1;
    }
    assert!(n > 80, "{n} keywords");
    // Everything the Build Keywords guide was asked to cover.
    let words: Vec<&str> = keywords::all().map(|k| k.word).collect();
    for w in [
        "box", "cube", "wall", "flat", "platform", "riser", "stage", "cylinder", "column", "pillar", "arch", "stairs", "steps", "ramp", "table", "crate", "frame", "m", "cm", "mm", "ft", "in", "W x D", "W x D x H", "wide", "deep", "long", "tall",
        "high", "thick", "wall thickness", "door", "doorway", "archway", "window", "opening", "cutout", "hollow", "open front", "open back", "triangular roof", "gable roof", "house style roof", "pitched roof", "hip roof", "flat roof", "sloped roof",
        "bevel", "front", "back", "left", "right", "center", "top", "bottom", "on floor", "grounded", "wood", "timber", "brick", "stone", "plaster", "painted", "metal", "steel", "fabric", "curtain", "glass",
    ] {
        assert!(words.contains(&w), "Build Keywords is missing '{w}'");
    }
}

#[test]
fn unknown_words_are_listed_and_nonsense_is_refused() {
    let x = p("a sparkly box 1m x 1m x 1m with a wobbly door");
    assert_eq!(x.ignored, vec!["sparkly".to_string(), "wobbly".to_string()]);
    assert_eq!(x.recipe.units[0].openings.len(), 1, "the rest is still built");
    for s in ["", "   ", "hello there", "flibbertigibbet", "2m x 3m"] {
        assert!(parse(s, &ParseOptions::default()).is_err(), "{s:?}");
    }
}

#[test]
fn too_big_doors_are_made_to_fit() {
    let x = p("a box 1m x 1m x 2m with a door 3m x 4m");
    let o = &x.recipe.units[0].openings[0];
    assert!(o.w < 1.0 && o.h < 2.0, "{o:?}");
    assert!(x.notes.iter().any(|n| n.contains("fit")), "{:?}", x.notes);
    let x = p("a box 500m x 1m x 1m");
    assert!(near(x.recipe.units[0].w, MAX_SIZE));
    // Silly numbers never make silly geometry.
    let mut x = r(HOUSE_BOX);
    x.units[0].w = f32::NAN;
    x.units[0].openings[0].x = f32::INFINITY;
    x.units[0].roof.as_mut().unwrap().pitch = 400.0;
    x.fit();
    for b in build(&x) {
        assert!(b.at.iter().chain(b.size.iter()).all(|v| v.is_finite()) && b.size.iter().all(|v| *v > 0.0));
    }
}

#[test]
fn recipes_survive_saving_and_rebuild_the_same() {
    for e in keywords::EXAMPLES {
        let x = r(e);
        let j = serde_json::to_string(&x).unwrap();
        let back: Recipe = serde_json::from_str(&j).unwrap();
        assert_eq!(back, x);
        assert_eq!(build(&back), build(&x));
    }
}

#[test]
fn whatever_is_typed_it_never_crashes() {
    let words = ["box", "1m", "x", "2", "door", "roof", "the", "open", "front", "with", "and", "5", "steps", "left", "of", "wall", "curtain", "45 degrees", "wide", "hollow", "house", "style", "arch", "on top", "corners", "'", "\"", ",", "½", "1/0", "-3m"];
    let mut seed = 12345u64;
    for _ in 0..4000 {
        let mut s = String::new();
        for _ in 0..12 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            s += words[(seed >> 33) as usize % words.len()];
            s.push(' ');
        }
        if let Ok(x) = parse(&s, &ParseOptions::default()) {
            for b in build(&x.recipe) {
                assert!(b.at.iter().chain(b.size.iter()).all(|v| v.is_finite()), "{s}");
            }
        }
    }
}
