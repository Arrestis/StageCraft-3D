// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The scenic lexicon: every word, curved pieces, cloths, foliage and furniture.

use stagecraft_objectgen::{keywords, lexicon::TERMS, *};

fn p(s: &str) -> Parsed {
    parse(s, &ParseOptions::default()).unwrap_or_else(|e| panic!("{s}: {e}"))
}
#[track_caller]
fn r(s: &str) -> Recipe {
    let x = p(s);
    assert!(x.ignored.is_empty(), "{s}: didn't understand {:?}", x.ignored);
    x.recipe
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.003
}
fn sound(s: &str, x: &Recipe) -> Vec<Block> {
    let b = build(x);
    assert!(!b.is_empty(), "{s}: nothing built");
    for k in &b {
        assert!(k.at.iter().chain(k.size.iter()).all(|v| v.is_finite()) && k.size.iter().all(|v| *v > 0.0), "{s}: {k:?}");
        assert!(k.opacity > 0.0 && k.opacity <= 1.0);
    }
    assert!(bounds(&b).0[1].abs() < 0.01, "{s}: stands on the floor");
    b
}

#[test]
fn every_word_in_the_lexicon_builds_its_thing() {
    for t in TERMS {
        for w in t.words {
            for s in [format!("a {w}"), format!("{w}s"), format!("a {w} 2m wide and 2.5m tall"), format!("a red {w} 6ft x 8ft")] {
                let x = r(&s);
                assert_eq!(x.units.len(), 1, "{s}");
                assert_eq!(x.units[0].base, t.base, "{s}");
                sound(&s, &x);
            }
            let x = r(&format!("a {w}"));
            if t.style != Style::Plain {
                assert_eq!(x.units[0].style, t.style, "{w}");
            }
            assert_eq!(x.units[0].label, t.label, "{w}");
        }
    }
}

/// The whole list asked for, heading by heading.
const ASKED: &[(&str, &str)] = &[
    ("", "flat, wall, broadway flat, hollywood flat, soft flat, hard flat, french flat, book flat, two-fold, hinged flat, partition, facade, box, box set, room, enclosure, house, cabin, shed, booth"),
    ("", "curved wall, curved flat, arc wall, serpentine wall, s-curve, cylinder, drum, rotunda, turret, bay, apse, alcove, curved platform, curved riser, revolve, turntable, disc, ring, curved stairs, spiral stairs, winding stairs, barrel vault, vaulted ceiling, dome, cupola, rounded arch, elliptical arch, curved truss"),
    ("", "backdrop, drop, painted drop, sky drop, forest backdrop, cityscape backdrop, cyclorama, cyc, curved cyc, wrap-around cyc, scrim, sharkstooth scrim, gauze, star drop, led star drop, leg, tormentor, border, teaser, valance, tab, traveler, curtain, drape, pleated curtain, swag, batten"),
    ("", "tree, oak tree, pine tree, willow, birch, palm tree, dead tree, stump, log, bush, shrub, hedge, topiary, boxwood, plant, potted plant, fern, grass, tall grass, reeds, flowers, flower bed, vine, ivy, creepers, hanging foliage, foliage, greenery, rock, boulder, stone outcrop, cliff"),
    ("", "platform, riser, rostrum, rostra, deck, steeldeck, metrodeck, dais, plinth, staging, level, orchestra pit filler, balcony, wagon, bandwagon, truck"),
    ("", "stairs, staircase, steps, step unit, treads, carriage, stringer, ramp, incline, rake, balustrade, banister, handrail, baluster, parapet, cheek wall"),
    ("", "arch, archway, proscenium, proscenium arch, portal, gothic arch, round arch, column, pillar, pilaster, pedestal, post, beam, lintel, header, truss"),
    ("a wall 4m x 3m with a ", "door, doorway, double door, shutter, entrance, exit, window, casement, rose window, arched window, opening, cutout, reveal, jamb, sill, casing, molding, wainscoting, cornice"),
    ("a box 2m x 2m with a ", "triangular roof, gable roof, pitched roof, house style roof, house roof, peaked roof, hip roof, shed roof, sloped roof, lean-to roof, flat roof, cornice, overhang"),
    ("", "table, round table, desk, workbench, counter, curved bar, bar, chair, armchair, stool, bench, curved bench, pew, sofa, couch, bed, bookshelf, shelving, cabinet, wardrobe, crate, barrel, chest"),
    ("a platform ", "2m, 200cm, 2000mm, 6ft, 18in, 2m x 1m, 2m x 1m x 40cm, 2m wide, 1m deep, 3m long, 40cm tall, 40cm high, 3cm thick, diameter 2m, downstage, DS, upstage, US, stage left, SL, stage right, SR, center, CS, front, back, top, bottom, on deck, on floor, grounded"),
    ("a curved wall ", "radius 3m, arc 120 degrees, 90 deg arc, 180°, chord 4m, curve"),
    ("a wall in ", "wood, timber, luan, plywood, pine, bark, foliage, leaves, moss, grass, muslin, canvas, scrim, velour, brick, stone, plaster, stucco, concrete, metal, steel, iron, glass, painted"),
];

#[test]
fn everything_asked_for_is_understood_and_listed() {
    let listed: String = keywords::all().map(|k| format!("|{}|", k.all_words().to_lowercase().replace(", ", "|").replace('-', " "))).collect();
    for (lead, words) in ASKED {
        for w in words.split(", ") {
            let s = format!("{lead}{w}");
            let x = r(&s);
            sound(&s, &x);
            let bare = w.to_lowercase().replace('-', " ");
            if lead.is_empty() && !["hollywood", "treads", "carriage", "stringer"].contains(&bare.as_str()) {
                assert!(listed.contains(&format!("|{bare}|")), "the guide doesn't list '{w}'");
            }
        }
    }
    let titles: Vec<&str> = keywords::categories().iter().map(|c| c.title).collect();
    assert_eq!(titles, ["Walls & Flats", "Curved Pieces", "Backdrops & Curtains", "Foliage & Nature", "Platforms & Wagons", "Stairs & Arches", "Arches & Columns", "Doors & Windows", "Roofs & Buildings", "Fences & Features", "Openings & Roofs", "Stairs, Hinged Flats & Set Dressing", "Furniture & Props", "Dimensions, Curves & Stage Directions", "Materials"]);
    for e in [
        "create a box 1m x 2m with a door in the front and a house style triangular roof",
        "curved wall 4m wide 3m tall with a 90 degree arc and arched doorway",
        "curved cyclorama backdrop 8m wide 5m tall",
        "pleated red velour curtain 6m wide 4.5m tall",
        "oak tree 3.5m tall with wide leafy canopy and a boxwood hedge 2m long",
    ] {
        assert!(keywords::EXAMPLES.contains(&e));
    }
}

#[test]
fn curved_walls_and_arches() {
    let x = r("curved wall 4m wide 3m tall with a 90 degree arc and arched doorway");
    let u = &x.units[0];
    assert_eq!((x.units.len(), u.base, u.arc), (1, Base::CurvedWall, 90.0));
    assert!(near(u.w, 4.0) && near(u.h, 3.0));
    assert!(near(u.bend_radius(), 4.0 * 0.5 / 45f32.to_radians().sin()), "radius {}", u.bend_radius());
    assert!(u.openings.len() == 1 && u.openings[0].arched && u.openings[0].kind == OpeningKind::Doorway);
    let b = sound("curved", &x);
    assert!(b.iter().any(|k| matches!(k.tool, Tool::ArcArch(..))), "the arch follows the curve");
    let (lo, hi) = bounds(&b);
    assert!(near(hi[0] - lo[0], 4.0), "4 m from end to end, not {}", hi[0] - lo[0]);
    assert!(near(hi[1], 3.0));
    // The pieces follow one another round the bend without gaps.
    let walls: Vec<(f32, f32)> = {
        let mut v: Vec<(f32, f32)> = b
            .iter()
            .filter_map(|k| match k.tool {
                Tool::Arc(_, sweep) if k.finish.is_none() && k.size[1] > 2.9 => Some((-k.rot - sweep * 0.5, -k.rot + sweep * 0.5)),
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    };
    assert_eq!(walls.len(), 2, "a piece each side of the doorway");
    assert!((walls[0].0 + 45.0).abs() < 0.1 && (walls[1].1 - 45.0).abs() < 0.1, "{walls:?}");

    for s in ["a curved wall radius 2m and 2.5m tall with an arc of 180 degrees", "a wall with a radius of 2m, 2.5m tall, with a 180° arc", "a wall 4m wide curved through 180 degrees 2.5m tall", "a semicircle wall 4m wide 2.5m tall"] {
        let x = r(s);
        let u = &x.units[0];
        assert_eq!(u.base, Base::CurvedWall, "{s}");
        assert!(near(u.arc, 180.0) && near(u.w, 4.0), "{s}: {} round, {} wide", u.arc, u.w);
    }
    // A radius and a width say how far round it goes.
    assert!((r("a curved wall 2m wide with a radius of 2m").units[0].arc - 60.0).abs() < 0.1);
    assert!((r("a curved wall chord 4m and 3m tall").units[0].w - 4.0).abs() < 0.01);
    // Feet and inches bend too.
    let x = r("a curved wall radius 6ft and 8ft tall with a 360 degree arc");
    assert!(near(x.units[0].w, 3.6576) && near(x.units[0].h, 2.4384));
    let x = r("a curved flat 2m x 2.4m");
    assert!(x.units[0].arc > 10.0 && x.units[0].label == "Curved flat");
    assert!(r("a convex curved wall 3m x 2.5m").units[0].convex);
}

#[test]
fn round_towers_take_doors_and_roofs() {
    let x = r("a turret 2m diameter 3m tall with a door and a cone roof");
    let u = &x.units[0];
    assert_eq!((u.base, u.arc, u.convex), (Base::CurvedWall, 360.0, true));
    assert!(near(u.w, 2.0) && u.roof.as_ref().map(|r| r.kind) == Some(RoofKind::Cone));
    let b = sound("turret", &x);
    let leaf = b.iter().find(|k| k.swing.is_some()).expect("a door");
    assert!(leaf.at[2] > 0.8, "it faces the audience: {:?}", leaf.at);
    let (lo, hi) = bounds(&b);
    assert!(hi[0] - lo[0] < 2.4 && hi[1] > 3.5);
}

#[test]
fn revolves_platforms_domes_and_stairs() {
    let x = r("a revolve 4m diameter 20cm high");
    assert!(x.units[0].base == Base::Disc && near(x.units[0].w, 4.0) && near(x.units[0].h, 0.2));
    let x = r("a curved platform 4m wide 1.2m deep 30cm high with a 120 degree arc");
    let u = &x.units[0];
    assert!(near(u.w, 4.0) && near(u.d, 1.2) && near(u.h, 0.3) && near(u.arc, 120.0));
    let x = r("a dome 3m diameter");
    assert!(near(x.units[0].w, 3.0) && near(x.units[0].h, 1.5), "half a ball");
    let x = r("spiral stairs 2m diameter 3m high");
    let b = sound("spiral", &x);
    assert!(x.units[0].treads >= 14 && x.units[0].rail);
    assert!(b.iter().filter(|k| matches!(k.tool, Tool::Arc(..))).count() >= 14, "a wedge for every tread");
    let x = r("a curved staircase 1m wide 1.8m high");
    assert!(x.units[0].rail && x.units[0].base == Base::CurvedStairs);
    let top = sound("stairs", &x).iter().filter(|k| matches!(k.tool, Tool::Arc(..))).map(|k| k.at[1] + k.size[1]).fold(0.0, f32::max);
    assert!((top - 1.8).abs() < 0.05, "the top tread is {top} m up");
    // Handrails over 75 cm, and only then.
    assert!(!r("stairs 1m wide and 70cm high").units[0].rail);
    let x = r("stairs 1m wide and 80cm high");
    assert!(x.units[0].rail && build(&x).len() > 4);
    assert!(r("stairs 50cm high with handrails").units[0].rail);
    let x = r("a platform 3m x 2m x 1m with stairs");
    assert!(x.units[1].rail && near(x.units[1].h, 1.0));
}

#[test]
fn drops_cycs_curtains_and_scrims() {
    let x = r("curved cyclorama backdrop 8m wide 5m tall");
    let u = &x.units[0];
    assert_eq!((x.units.len(), u.base), (1, Base::Cyc));
    assert!(near(u.w, 8.0) && near(u.h, 5.0) && u.arc >= 90.0);
    let (lo, hi) = bounds(&sound("cyc", &x));
    assert!((hi[0] - lo[0] - 8.0).abs() < 0.15 && hi[1] >= 4.9, "{:?} {:?}", lo, hi);
    assert_eq!(x.tag(), Tag::SoftGoods);
    let x = r("pleated red velour curtain 6m wide 4.5m tall");
    let u = &x.units[0];
    assert_eq!((u.base, u.finish.kind, u.finish.color), (Base::Curtain, FinishKind::Velour, [176, 42, 42]));
    assert!(near(u.w, 6.0) && near(u.h, 4.5) && u.pleats > 1.0);
    assert!(sound("curtain", &x).iter().any(|k| matches!(k.tool, Tool::Drape(_))));
    // See-through scrim; lit stars; painted sky.
    let b = sound("scrim", &r("a sharkstooth scrim 8m x 5m"));
    assert!(b.iter().any(|k| k.opacity < 0.6), "you can see through it");
    assert!(sound("drop", &r("a backdrop 8m x 5m")).iter().all(|k| k.opacity == 1.0));
    let b = sound("stars", &r("an LED star drop 8m x 5m"));
    assert!(b.iter().any(|k| matches!(k.tool, Tool::Stars(..)) && k.glow > 0.0));
    let sky = sound("sky", &r("a sky drop 8m x 5m"));
    let mut colours: Vec<[u8; 3]> = sky.iter().filter_map(|k| k.finish.map(|f| f.color)).collect();
    colours.dedup();
    assert!(colours.len() > 6, "a gradient, not one colour");
    assert_eq!(r("a backdrop 8m x 5m with a forest").units[0].style, Style::Forest);
    // Hung overhead.
    let x = r("a border 8m wide hung at 5m");
    assert!(near(x.hang(), 5.0));
    assert!(r("a batten").hang() > 2.0 && r("a curtain").hang() == 0.0);
    // In a wall, a curtain hangs in the doorway.
    assert_eq!(r("a wall 3m x 2.6m with a doorway and a curtain").units[0].openings[0].kind, OpeningKind::Curtain);
    assert_eq!(r("a proscenium arch 8m x 5m with a red curtain").units[1].place, Place::Back);
}

#[test]
fn trees_hedges_and_rocks() {
    let x = r("oak tree 3.5m tall with wide leafy canopy and a boxwood hedge 2m long");
    assert_eq!(x.units.iter().map(|u| u.base).collect::<Vec<_>>(), [Base::Tree, Base::Hedge]);
    let (t, h) = (&x.units[0], &x.units[1]);
    assert!(near(t.h, 3.5) && t.style == Style::Oak && t.w > 2.6, "a wide top: {}", t.w);
    assert!(near(h.w, 2.0) && h.h < 2.0);
    let b = sound("tree", &x);
    assert!(b.iter().any(|k| matches!(k.tool, Tool::Leaves(..))) && b.iter().any(|k| matches!(k.tool, Tool::LeafBox(..))));
    let (_, hi) = bounds(&b);
    assert!((hi[1] - 3.5).abs() < 0.3, "{} m tall", hi[1]);
    assert_eq!(x.tag(), Tag::Nature);
    for (s, style) in [("a pine tree 4m tall", Style::Pine), ("a willow", Style::Willow), ("a birch 5m tall", Style::Birch), ("a palm tree", Style::Palm), ("a dead tree 3m high", Style::Dead)] {
        let x = r(s);
        assert_eq!((x.units[0].base, x.units[0].style), (Base::Tree, style), "{s}");
        let b = sound(s, &x);
        let n = b.iter().filter(|k| matches!(k.tool, Tool::Leaves(..) | Tool::Blades(..))).count();
        assert_eq!(n == 0, style == Style::Dead, "{s}: {n} bunches of leaves");
    }
    // More leaves when asked.
    let count = |s: &str| -> u32 { build(&r(s)).iter().map(|k| if let Tool::Leaves(n, _) = k.tool { n } else { 0 }).sum() };
    assert!(count("a leafy tree") > count("a tree") && count("a tree") > count("a sparse tree"));
    // The same words grow the same tree.
    assert_eq!(build(&r("an oak tree")), build(&r("an oak tree")));
    // Ivy with a wall is set dressing: draped along the top and climbing one end.
    let x = r("a stone wall 3m x 2.4m with ivy");
    assert_eq!(x.units.len(), 1);
    assert!(x.units[0].dressing.ivy);
    // Told where to go, it is a part of its own.
    let x = r("a stone wall 3m x 2.4m with ivy in front");
    assert_eq!((x.units[1].base, x.units[1].place), (Base::Vine, Place::Front));
    assert_eq!(r("an ivy wall 3m x 2.4m").units[0].finish.kind, FinishKind::Foliage);
    let x = r("a rock 2m wide");
    assert!(near(x.units[0].w, 2.0) && x.units[0].h > 1.0, "grows in proportion");
}

#[test]
fn furniture_and_dressing() {
    let x = r("a table and four chairs");
    assert_eq!((x.units[0].base, x.units[1].base, x.units[1].count), (Base::Table, Base::Chair, 4));
    assert_eq!(r("a table with four legs").units.len(), 1);
    assert!(r("a curved bar 3m wide").units[0].arc > 60.0);
    let x = r("a wall 4m x 3m with a window and shutters, wainscoting and a cornice");
    assert!(x.units[0].dado && x.units[0].cornice && x.units[0].openings[0].shutters);
    assert_eq!(r("a stone wall 4m x 4m with a rose window").units[0].openings[0].kind, OpeningKind::Rose);
    assert!(near(r("a wall 3m x 2.6m with a doorway and reveal 30cm").units[0].openings[0].reveal, 0.3));
    let x = r("a facade");
    assert_eq!(x.units[0].openings.len(), 3);
    for (s, tag) in [("a box", Tag::Architecture), ("a curved wall", Tag::Curved), ("a sofa", Tag::Furniture), ("a curved platform", Tag::Curved), ("steps", Tag::Levels), ("a curved cyc", Tag::SoftGoods)] {
        assert_eq!(r(s).tag(), tag, "{s}");
    }
}

#[test]
fn where_on_the_stage() {
    assert_eq!(r("an oak tree upstage left").spot, Some((1, -1)));
    assert_eq!(r("a sofa DSR").spot, Some((-1, 1)));
    assert_eq!(r("a table centre stage").spot, None);
    assert_eq!(r("a box 2m x 2m with a door on the stage left side").units[0].openings[0].face, Face::Right);
    assert_eq!(r("a box 2m x 2m with a window upstage").units[0].openings[0].face, Face::Back);
}

/// Recipes saved by version 0.11 have none of the new settings.
#[test]
fn older_recipes_still_open() {
    let old = r#"{"prompt":"a wall","name":"Wall","units":[{"base":"wall","label":"Wall","w":3.0,"d":0.1,"h":2.4,"count":1,"wall_t":0.05,"finish":{"kind":"brick","color":[1,2,3]},"place":"beside","openings":[{"kind":"door","face":"front","w":0.8,"h":2.0,"x":0.0,"sill":0.0}]}]}"#;
    let mut x: Recipe = serde_json::from_str(old).unwrap();
    x.fit();
    assert_eq!((x.units[0].opacity, x.units[0].pleats, x.units[0].arc), (1.0, 1.0, 0.0));
    sound("old", &x);
}

/// Every kind in "Add a part" builds at any sensible size and setting.
#[test]
fn every_kind_stands_up_to_every_setting() {
    for b in Base::ALL {
        for k in 0..6u32 {
            let mut u = Unit::new(b);
            let f = [0.05, 0.4, 1.0, 2.5, 9.0, 40.0][k as usize];
            (u.w, u.h) = (u.w * f, u.h * f);
            u.arc = [0.0, 10.0, 90.0, 180.0, 360.0, 720.0][k as usize];
            (u.density, u.pleats, u.opacity) = (f, f, f);
            (u.convex, u.rail, u.dado, u.cornice, u.seed) = (k % 2 == 0, k % 3 == 0, true, true, k * 99);
            u.treads = k * 20;
            u.openings = OpeningKind::ALL.iter().map(|o| Opening::new(*o, Face::Front)).collect();
            for style in Style::of(b).iter().chain([&Style::Plain]) {
                u.style = *style;
                let mut x = Recipe { prompt: String::new(), name: String::new(), units: vec![u.clone()], spot: None, mirror: [false; 3] };
                x.fit();
                let n = build(&x).len();
                sound(&format!("{b:?} {style:?} {k}"), &x);
                assert!(n < 1500, "{b:?} {style:?}: {n} blocks is too many");
                assert!(!x.tool_steps(&|m| format!("{m:.2}")).is_empty());
            }
        }
    }
}
