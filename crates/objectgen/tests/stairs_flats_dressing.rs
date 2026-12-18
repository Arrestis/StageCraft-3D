// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Curved stairs turning left and right, step sizes and railings; hinged flats, book flats and
//! double flat doors on boxes; wallpaper and plants.

use stagecraft_objectgen::*;

fn r(s: &str) -> Recipe {
    let x = parse(s, &ParseOptions::default()).unwrap_or_else(|e| panic!("{s}: {e}"));
    assert!(x.ignored.is_empty(), "{s}: didn't understand {:?}", x.ignored);
    x.recipe
}

fn near(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() < tol
}

/// Where the tread of each step is, in order up the flight: (x, z) of its middle.
fn treads(b: &[Block]) -> Vec<(f32, f32, f32)> {
    let mut v: Vec<(f32, f32, f32)> = b.iter().filter(|k| matches!(k.tool, Tool::Arc(..)) && k.finish.is_some()).map(|k| (k.at[0], k.at[1], k.at[2])).collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

#[test]
fn curved_stairs_turn_the_way_asked() {
    let right = r("curved stairs curving right 3m tall with banisters on both sides");
    let left = r("curved stairs curving left 3m tall with banisters on both sides");
    let (ur, ul) = (&right.units[0], &left.units[0]);
    assert_eq!(ur.base, Base::CurvedStairs);
    assert!(!ur.turn_left && ul.turn_left);
    assert!(near(ur.h, 3.0, 1e-3));
    assert_eq!(ur.rail_side, RailSide::Both);
    assert_eq!(ur.rail_style, RailStyle::Turned);
    assert!(ur.rail);
    // Right: the first step is on the audience's left and the flight climbs to their right
    // (clockwise from above). Left is the mirror image.
    let tr = treads(&build(&right));
    let tl = treads(&build(&left));
    assert_eq!(tr.len(), ur.treads as usize);
    assert!(tr[0].0 < 0.0 && tr[tr.len() - 1].0 > 0.0, "right turn climbs left to right: {:?}", (tr[0], tr[tr.len() - 1]));
    assert!(tl[0].0 > 0.0 && tl[tl.len() - 1].0 < 0.0, "left turn climbs right to left");
    for (a, b) in tr.iter().zip(&tl) {
        assert!(near(a.0, -b.0, 1e-3) && near(a.2, b.2, 1e-3), "mirror images");
    }
}

#[test]
fn riser_and_tread_sizes_set_the_steps() {
    let x = r("curved stairs 1.8m tall riser height 0.15m tread depth 0.3m");
    let u = &x.units[0];
    assert_eq!(u.treads, 12, "1.8 m of 0.15 m risers");
    assert!(near(u.riser_now(), 0.15, 1e-3));
    assert!(near(u.tread_now(), 0.3, 1e-3), "tread {}", u.tread_now());
    // Straight stairs: the depth follows the treads.
    let s = r("stairs 1m wide 0.9m high step height 0.18m step length 0.25m");
    let u = &s.units[0];
    assert_eq!(u.treads, 5);
    assert!(near(u.d, 1.25, 1e-3));
    // More steps at the same riser: the height follows.
    let mut u = u.clone();
    u.treads = 8;
    u.h = u.treads as f32 * u.riser;
    let mut rr = Recipe { units: vec![u], ..s };
    rr.fit();
    assert!(near(rr.units[0].h, 1.44, 1e-3) && rr.units[0].treads == 8);
}

#[test]
fn railings_go_where_asked() {
    let count = |s: &str| {
        let x = r(s);
        let b = build(&x);
        // Newel posts: one at each end of each railing.
        let newels = b.iter().filter(|k| k.tool == Tool::Sphere).count();
        (x.units[0].rail_side, newels)
    };
    assert_eq!(count("stairs 1m wide 1.2m high with banisters on both sides"), (RailSide::Both, 4));
    assert_eq!(count("stairs 1m wide 1.2m high with a banister on the left"), (RailSide::Left, 2));
    assert_eq!(count("curved stairs curving left 2m high with banisters on the right"), (RailSide::Right, 2));
    let pipe = r("stairs 1m wide 1.2m high with pipe rails");
    assert_eq!(pipe.units[0].rail_style, RailStyle::Pipe);
    // Closer balusters, more of them.
    let mut x = r("stairs 1m wide 1.2m high with banisters");
    let n0 = build(&x).len();
    x.units[0].baluster_gap = 0.08;
    x.fit();
    assert!(build(&x).len() > n0);
    // Railing height.
    x.units[0].rail_h = 1.1;
    let top = bounds(&build(&x)).1[1];
    assert!(top > 1.2 + 1.1, "rail reaches {top}");
}

#[test]
fn box_with_two_hinged_flats_meeting_in_the_middle() {
    let x = r("box 3m x 2m with 2 hinged flats in the front meeting in the middle that open outward, floral wallpaper inside and potted plants");
    assert_eq!(x.units.len(), 1, "plants become set dressing: {:?}", x.units.iter().map(|u| &u.label).collect::<Vec<_>>());
    let u = &x.units[0];
    assert_eq!(u.openings.len(), 1);
    let o = &u.openings[0];
    assert_eq!(o.kind, OpeningKind::FlatDoors);
    assert_eq!(o.face, Face::Front);
    assert!(!o.inward);
    assert_eq!(u.dressing.paper, Paper::Floral);
    assert_eq!(u.dressing.side, PaperSide::Inside);
    assert!(u.dressing.potted);
    let b = build(&x);
    let leaves: Vec<&Block> = b.iter().filter(|k| k.swing.as_ref().map(|s| s.label.ends_with("flat")).unwrap_or(false) && k.tool == Tool::Box && k.paint.is_none() && k.size[2] > 0.02).collect();
    assert_eq!(leaves.len(), 2);
    // Hinged on the jambs, meeting exactly in the middle: no gap, no overlap.
    let (l, rgt) = if leaves[0].at[0] < leaves[1].at[0] { (leaves[0], leaves[1]) } else { (leaves[1], leaves[0]) };
    let l_inner = l.at[0] + l.size[0] * 0.5;
    let r_inner = rgt.at[0] - rgt.size[0] * 0.5;
    assert!(near(l_inner, 0.0, 1e-4) && near(r_inner, 0.0, 1e-4), "meet at {l_inner} / {r_inner}");
    assert!(near(l.at[0] - l.size[0] * 0.5, -u.w * 0.5 + u.wall_t, 1e-3), "left leaf hinges on the jamb");
    let (ls, rs) = (l.swing.as_ref().unwrap(), rgt.swing.as_ref().unwrap());
    assert_eq!((ls.side, rs.side), (-1, 1));
    assert!(ls.outwards && rs.outwards);
    assert!(ls.max_deg >= 180.0);
    // Wallpaper inside: papered skins behind the leaves swing with them.
    let papered: Vec<&Block> = b.iter().filter(|k| k.paint.map(|p| p.paper == Paper::Floral).unwrap_or(false)).collect();
    assert!(papered.iter().any(|k| k.swing.is_some()), "the paper on the flats swings with them");
    assert!(papered.iter().all(|k| k.at[2] < u.d * 0.5), "paper is on the inside");
    // Potted plants either side.
    assert!(b.iter().filter(|k| matches!(k.tool, Tool::Blades(..))).count() >= 2);
}

#[test]
fn asymmetric_split_and_one_leaf_open() {
    let mut x = r("box 3m x 2m x 2.4m with double flat doors in the front");
    {
        let o = &mut x.units[0].openings[0];
        o.split = 0.7;
        o.open_deg = 0.0;
        o.open_right = Some(90.0);
        o.inward = true;
    }
    x.fit();
    let b = build(&x);
    let leaves: Vec<&Block> = b.iter().filter(|k| k.swing.as_ref().map(|s| s.label.ends_with("flat")).unwrap_or(false) && k.tool == Tool::Box && k.size[2] > 0.02).collect();
    let w = x.units[0].openings[0].w;
    let lw: Vec<f32> = leaves.iter().map(|k| k.size[0]).collect();
    assert!(lw.iter().any(|v| near(*v, w * 0.7, 1e-3)) && lw.iter().any(|v| near(*v, w * 0.3, 1e-3)), "{lw:?} of {w}");
    assert!(leaves.iter().all(|k| !k.swing.as_ref().unwrap().outwards));
    assert!(leaves.iter().any(|k| k.swing.as_ref().unwrap().open_deg == 90.0) && leaves.iter().any(|k| k.swing.as_ref().unwrap().open_deg == 0.0));
}

#[test]
fn hinged_and_book_flats() {
    let x = r("hinged book flat 2.4m wide 3m tall with wainscoting and climbing ivy");
    let u = &x.units[0];
    assert_eq!(u.hinged(), HingeEdge::Centre);
    assert!(near(u.w, 2.4, 1e-3) && near(u.h, 3.0, 1e-3));
    assert_eq!(u.dressing.paper, Paper::Wainscot);
    assert!(u.dressing.ivy);
    assert_eq!(x.units.len(), 1);
    let b = build(&x);
    let leaves: Vec<&Block> = b.iter().filter(|k| k.swing.is_some() && k.paint.is_none() && k.tool == Tool::Box && k.finish.is_none()).collect();
    assert_eq!(leaves.len(), 2);
    // The ivy grows on the leaves and swings with them.
    assert!(b.iter().any(|k| matches!(k.tool, Tool::Leaves(..)) && k.swing.is_some()));
    assert!(leaves.iter().all(|k| k.swing.as_ref().unwrap().side != 0));

    let h = r("a hinged flat 1.2m x 2.4m hinged on the right opening inward");
    let u = &h.units[0];
    assert_eq!(u.hinged(), HingeEdge::Right);
    assert!(u.swing_in);
    let b = build(&h);
    let leaf = b.iter().find(|k| k.swing.is_some()).unwrap();
    assert_eq!(leaf.swing.as_ref().unwrap().side, 1);
    assert!(!leaf.swing.as_ref().unwrap().outwards);

    let p = r("bi-parting flats 2.4m wide 2.4m tall opening outward");
    assert_eq!(p.units[0].hinged(), HingeEdge::Pair);
    assert_eq!(build(&p).iter().filter(|k| k.swing.is_some()).count(), 2);
}

#[test]
fn wallpapers_and_greenery() {
    for (words, paper) in [("a wall 3m x 2.4m with striped wallpaper", Paper::Striped), ("a flat with damask wallpaper", Paper::Damask), ("a wall with brick veneer", Paper::Brick), ("a wall with peeling wallpaper", Paper::Peeling), ("a flat with wallpaper", Paper::Damask)] {
        let x = r(words);
        assert_eq!(x.units[0].dressing.paper, paper, "{words}");
        let b = build(&x);
        // A flat is papered on its front.
        assert!(b.iter().any(|k| k.paint.map(|p| p.paper == paper).unwrap_or(false) && k.at[2] > 0.0), "{words}");
    }
    let x = r("a wall 3m x 2.4m with a window and window boxes and hanging vines and ferns");
    let d = &x.units[0].dressing;
    assert!(d.window_boxes && d.ivy && d.ferns, "{d:?}");
    let x = r("a dressed box 2m x 2m x 2.4m with a door");
    assert!(x.units[0].dressing.potted);
    // Plants told where to go stay a part of their own.
    let x = r("a wall with a potted plant on the left");
    assert_eq!(x.units.len(), 2);
}

#[test]
fn old_recipes_still_open() {
    // A recipe saved before these settings existed.
    let old = r#"{"prompt":"","name":"Steps","units":[{"base":"curved_stairs","label":"Curved stairs","w":1.0,"d":2.0,"h":1.2,"count":1,"wall_t":0.05,"treads":6,"finish":{"kind":"wood","color":[1,2,3]},"place":"beside","rail":true}]}"#;
    let mut x: Recipe = serde_json::from_str(old).unwrap();
    x.fit();
    let u = &x.units[0];
    assert!(!u.turn_left && u.riser == 0.0 && u.tread == 0.0);
    assert_eq!(u.treads, 6);
    assert!(near(u.rail_h, 0.9, 1e-6) && u.newels);
    assert!(u.dressing.is_bare());
    assert!(!build(&x).is_empty());
}

/// Which way a path of points turns, seen from above with upstage at the top: below 0 =
/// clockwise (a right turn as you climb), above 0 = anticlockwise (left).
fn turning(pts: &[(f32, f32, f32)]) -> f32 {
    let mut t = 0.0;
    for w in pts.windows(3) {
        let (a, b) = ((w[1].0 - w[0].0, -(w[1].2 - w[0].2)), (w[2].0 - w[1].0, -(w[2].2 - w[1].2)));
        t += a.0 * b.1 - a.1 * b.0;
    }
    t
}

#[test]
fn left_means_anticlockwise_and_right_clockwise_as_you_climb() {
    for words in ["curved stairs 2m tall", "spiral stairs 2m diameter 3m high"] {
        let right = r(&format!("{words} curving right"));
        let left = r(&format!("{words} curving left"));
        let (tr, tl) = (treads(&build(&right)), treads(&build(&left)));
        let tr: Vec<_> = if tr.is_empty() { build(&right).iter().filter(|k| matches!(k.tool, Tool::Arc(..))).map(|k| (k.at[0], k.at[1], k.at[2])).collect() } else { tr };
        let tl: Vec<_> = if tl.is_empty() { build(&left).iter().filter(|k| matches!(k.tool, Tool::Arc(..))).map(|k| (k.at[0], k.at[1], k.at[2])).collect() } else { tl };
        let mut tr = tr;
        let mut tl = tl;
        tr.sort_by(|a, b| a.1.total_cmp(&b.1));
        tl.sort_by(|a, b| a.1.total_cmp(&b.1));
        assert!(turning(&tr) < 0.0, "{words} curving right turns clockwise: {}", turning(&tr));
        assert!(turning(&tl) > 0.0, "{words} curving left turns anticlockwise: {}", turning(&tl));
    }
    // Inner radius on the side it turns to: right turn, right-hand railing on the inside.
    let x = r("curved stairs 2m tall curving right with a banister on the right");
    let u = &x.units[0];
    assert_eq!((u.turn_left, u.rail_side), (false, RailSide::Right));
}

#[test]
fn named_stairs_turn_both_ways() {
    for feat in ["l shaped stairs", "switchback stairs", "winder stairs", "helical stairs", "spiral ramp"] {
        let right = r(&format!("{feat} curving right"));
        let left = r(&format!("{feat} curving left"));
        assert!(right.units[0].has_turn(), "{feat}");
        assert!(!right.units[0].turn_left && left.units[0].turn_left, "{feat}");
        let (br, bl) = (build(&right), build(&left));
        assert_ne!(br, bl, "{feat}: left and right differ");
        let mut m = br.clone();
        mirror_x(&mut m);
        assert_eq!(m.len(), bl.len());
        for (a, b) in m.iter().zip(&bl) {
            assert!(near(a.at[0], b.at[0], 1e-4) && near(a.at[2], b.at[2], 1e-4), "{feat}: left is right in a mirror");
        }
    }
}

#[test]
fn mirroring_anything() {
    // Stairs on their own turn the other way, keeping their steps and railings.
    let x = r("curved stairs 2m tall step height 16cm curving right with banisters on the left mirrored");
    let u = &x.units[0];
    assert!(u.turn_left && !x.mirror[0]);
    assert_eq!(u.rail_side, RailSide::Right);
    assert!(near(u.riser, 0.16, 1e-4));
    assert!(r("l shaped stairs mirrored").units[0].turn_left);
    // Anything else is mirrored block by block; hinges change sides.
    let plain = r("a wall 3m x 2.4m with a door on the left");
    let m = r("a wall 3m x 2.4m with a door on the left mirrored");
    assert!(m.mirror[0]);
    let (bp, bm) = (build(&plain), build(&m));
    let door = |b: &[Block]| b.iter().find(|k| k.swing.is_some()).map(|k| (k.at[0], k.swing.as_ref().unwrap().side)).unwrap();
    let (dp, dm) = (door(&bp), door(&bm));
    assert!(near(dp.0, -dm.0, 1e-4) && dp.1 == -dm.1, "{dp:?} / {dm:?}");
    let z = r("a box 2m x 2m x 2m with a door in the front mirrored front to back");
    assert!(z.mirror[2] && build(&z).iter().filter(|k| k.swing.is_some()).all(|k| k.at[2] < 0.0), "the door is at the back");
    assert!(r("an arch upside down").mirror[1]);
    // Mirrored twice is not mirrored.
    let mut b = bp.clone();
    mirror_x(&mut b);
    mirror_x(&mut b);
    for (a, c) in b.iter().zip(&bp) {
        assert!(near(a.at[0], c.at[0], 1e-5) && near(a.rot.rem_euclid(360.0), c.rot.rem_euclid(360.0), 1e-3));
    }
}

#[test]
fn grand_pianos_five_and_nine_feet_with_lids_and_benches() {
    let lid = |x: &Recipe| build(x).iter().find(|k| k.swing.as_ref().map(|s| s.label == "Lid").unwrap_or(false)).map(|k| k.swing.as_ref().unwrap().open_deg).unwrap();
    for (words, len) in [("a baby grand piano", 1.52), ("a concert grand piano", 2.74), ("a baby grand", 1.52), ("concert grand", 2.74)] {
        let x = r(words);
        let u = &x.units[0];
        assert_eq!(u.base, Base::Piano, "{words}");
        assert!(near(u.w, len, 1e-3), "{words}: {} long", u.w);
        assert!(u.bench);
        // The piano itself (without its bench) is that long, and stands on the floor.
        let b: Vec<Block> = build(&x).into_iter().filter(|k| k.at[0] > -u.w * 0.5 - 0.01).collect();
        let (lo, hi) = bounds(&b);
        assert!(near(hi[0] - lo[0], len, 0.03), "{words}: {}", hi[0] - lo[0]);
        assert!(lo[1].abs() < 1e-3);
        assert!(near(lid(&x), 38.0, 1e-3), "full stick unless told");
    }
    assert!(near(lid(&r("a baby grand piano with the lid at half stick")), 15.0, 1e-3));
    assert!(near(lid(&r("a concert grand piano with the lid closed")), 0.0, 1e-3));
    let nb = r("a grand piano with no bench");
    assert!(!nb.units[0].bench);
    assert!(build(&nb).len() < build(&r("a grand piano")).len());
    // "grand" alone still means big.
    assert_ne!(r("a grand arch").units[0].base, Base::Piano);
}
