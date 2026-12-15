// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Plain English about the stage. Two sorts:
//! - a compound unit ("a box 2m x 1.5m x 2m with a door, a porch with columns, hinged side
//!   flats and caster wheels"), which becomes one stage object;
//! - an order ("swap the left wall for hinged flats", "open the door on cue 27.5",
//!   "fly out the gauze").
//!
//! It goes ahead with sensible choices and says what it assumed. It only asks when the words
//! could mean two different things.

use crate::app::App;
use crate::compound::*;
use crate::model::*;
use crate::scene::OBJ_PIECE;
use crate::structbuild;
use crate::structcue;
use stagecraft_objectgen as gen;

/// What some words mean.
#[derive(Debug)]
pub enum Reading {
    /// A new unit, and what was assumed.
    Build(Box<StageObject>, Vec<String>),
    /// A change to a unit: the steps, and the cue to do them on.
    Order(Vec<Step>, Option<String>),
    /// Fly something in or out.
    Fly { what: String, out: bool },
    /// It needs an answer first.
    Ask(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Wall(CardinalSide, WallSlot),
    Roof(RoofStyle),
    /// Open (or shut) the joints with this in their name; None = everything.
    Open(Option<String>, bool, Option<f32>),
    Brakes(bool),
    /// Metres towards stage left and towards the audience.
    Roll(f32, f32),
    Turn(f32),
    Paint(Target, [u8; 3]),
    Add(NewPart, CardinalSide),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    All,
    Side(CardinalSide),
    Roof,
    Doors,
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().replace("half body", "halfbody").split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '-')).filter(|w| !w.is_empty()).map(|w| w.trim_matches('.').to_string()).collect()
}
fn has(w: &[String], any: &[&str]) -> bool {
    w.iter().any(|x| any.contains(&x.as_str()))
}
fn sides(w: &[String]) -> Vec<CardinalSide> {
    let mut v = Vec::new();
    for x in w {
        let s = match x.as_str() {
            "front" => CardinalSide::Front,
            "back" | "rear" => CardinalSide::Back,
            "left" => CardinalSide::Left,
            "right" => CardinalSide::Right,
            _ => continue,
        };
        if !v.contains(&s) {
            v.push(s);
        }
    }
    if v.is_empty() && has(w, &["side", "sides", "both"]) {
        v = vec![CardinalSide::Left, CardinalSide::Right];
    }
    v
}
fn colour(w: &[String]) -> Option<[u8; 3]> {
    w.iter().find_map(|x| gen::colour(x))
}
fn count(w: &[String]) -> Option<u8> {
    w.iter().find_map(|x| match x.as_str() {
        "one" | "single" => Some(1),
        "two" | "pair" | "double" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        _ => x.parse::<u8>().ok(),
    })
}
fn roof_style(w: &[String]) -> Option<RoofStyle> {
    use RoofStyle::*;
    for x in w {
        let s = match x.as_str() {
            "gable" | "pitched" | "triangular" | "peaked" | "house-style" => GablePitched,
            "hip" | "hipped" | "pyramid" => HipOrPyramid,
            "skillion" | "sloped" | "sloping" | "lean-to" | "shed" => SingleSlopeSkillion,
            "flat" | "deck" | "walkable" => FlatDeck { walkable: true, parapet: has(w, &["parapet"]) },
            "gambrel" | "barn" => GambrelBarn,
            "mansard" | "french" => Mansard,
            "barrel" | "vault" | "vaulted" | "arched" | "curved" => ArchedBarrelVault,
            "pagoda" => CurvedPagoda,
            "pergola" | "truss" | "open" => OpenTrussPergola,
            _ => continue,
        };
        return Some(s);
    }
    None
}
fn slot_of(w: &[String], s: &StageObject, side: CardinalSide, len: &[f32]) -> Option<WallSlot> {
    let choices = s.wall_choices(side);
    let pick = |f: &dyn Fn(&WallSlot) -> bool| choices.iter().copied().find(|c| f(c));
    let mut k = if has(w, &["hinged", "hinge"]) {
        pick(&|c| matches!(c, WallSlot::HingedFlats { .. }))
    } else if has(w, &["arch", "archway"]) {
        pick(&|c| matches!(c, WallSlot::ArchOpening { .. }))
    } else if has(w, &["door", "doorway", "doors"]) {
        pick(&|c| matches!(c, WallSlot::Doorway { .. }))
    } else if has(w, &["window", "windows"]) {
        let want = has(w, &["sliding", "slide"]);
        pick(&|c| matches!(c, WallSlot::Window { sliding, .. } if *sliding == want))
    } else if has(w, &["open", "nothing", "opening", "no"]) {
        Some(WallSlot::OpenSide)
    } else if has(w, &["solid", "flat", "plain", "wall"]) {
        Some(WallSlot::SolidFlat)
    } else {
        None
    }?;
    match &mut k {
        WallSlot::HingedFlats { panel_count, .. } => {
            if let Some(n) = count(w) {
                *panel_count = n.clamp(1, 8);
            }
        }
        WallSlot::Doorway { width_m, height_m } | WallSlot::Window { width_m, height_m, .. } | WallSlot::ArchOpening { width_m, height_m } => {
            if let Some(x) = len.first() {
                *width_m = *x;
            }
            if let Some(x) = len.get(1) {
                *height_m = *x;
            }
        }
        _ => {}
    }
    Some(k)
}

const BODIES: &[&str] = &["box", "house", "hut", "cabin", "shed", "cottage", "unit", "room", "booth", "structure", "barn", "caravan", "shop", "building", "tower", "wagon", "truck"];
const VERBS: &[&str] = &["swap", "replace", "change", "open", "close", "shut", "lock", "unlock", "release", "roll", "move", "slide", "push", "turn", "rotate", "spin", "paint", "colour", "color", "fly", "add"];

/// Is this about the stage, rather than a plain object? Says what will happen if so.
pub fn about(text: &str, unit: f32) -> Option<String> {
    match read(text, unit, &StageObject::starter())? {
        Reading::Build(s, notes) => {
            let d = s.dimensions;
            let mut t = format!("One unit: {}, {:.2} × {:.2} × {:.2} m, {} moving part{}", s.name, d.width_m, d.depth_m, d.height_m, s.joints.len(), if s.joints.len() == 1 { "" } else { "s" });
            for n in notes {
                t.push_str("\n· ");
                t.push_str(&n);
            }
            Some(t)
        }
        Reading::Order(steps, cue) => Some(format!("{} change{}{}", steps.len(), if steps.len() == 1 { "" } else { "s" }, cue.map(|c| format!(", on cue {c}")).unwrap_or_default())),
        Reading::Fly { what, out } => Some(format!("Fly {} the {what}", if out { "out" } else { "in" })),
        Reading::Ask(q) => Some(q),
    }
}

/// Read some words. `s` = the unit an order would change.
pub fn read(text: &str, unit: f32, s: &StageObject) -> Option<Reading> {
    let w = words(text);
    let first = w.iter().find(|x| !matches!(x.as_str(), "please" | "now" | "then" | "on" | "at" | "cue" | "lx"))?;
    let verb = VERBS.contains(&first.as_str()) || (has(&w[..1], &["make", "put"]) && has(&w, &["roof"]) && w.get(1).map(|x| x == "the" || x == "a" || x == "on").unwrap_or(false) && !has(&w, BODIES)) || (matches!(w[0].as_str(), "on" | "at" | "cue" | "lx") && has(&w, VERBS));
    if verb {
        return order(text, unit, s);
    }
    let body = has(&w, BODIES);
    // "two hinged flats meeting in the middle that open outward": Text to Object's flat doors.
    let doors_of_flats = has(&w, &["meeting", "meet", "middle", "outward", "outwards", "inward", "inwards", "biparting", "parting"]);
    let compound = has(&w, &["porch", "veranda", "verandah", "wheels", "wheel", "casters", "castors", "caster", "castor", "drawer", "drawers"]) || (has(&w, &["hinged"]) && has(&w, &["flat", "flats", "wall", "walls", "side", "sides", "panel", "panels"]) && !doors_of_flats) || has(&w, &["chandelier", "sconce"]);
    if !(body && compound) {
        return None;
    }
    Some(build(text, unit))
}

/// Pieces of a description: cut at "with", "and" and commas, keeping "left and right" whole.
fn clauses(text: &str) -> Vec<String> {
    let t = format!(" {} ", text.to_lowercase().replace('\n', " "));
    let t = t.replace(" with ", "|").replace(" and ", "|").replace(", ", "|").replace("; ", "|").replace(" plus ", "|").replace(" then ", "|").replace(". ", "|");
    let mut v: Vec<String> = Vec::new();
    for c in t.split('|').map(str::trim).filter(|c| !c.is_empty()) {
        let w = words(c);
        let only_side = !w.is_empty() && w.iter().all(|x| matches!(x.as_str(), "left" | "right" | "front" | "back" | "side" | "sides" | "the" | "on"));
        match v.last_mut() {
            Some(l) if only_side => {
                l.push(' ');
                l.push_str(c);
            }
            _ => v.push(c.to_string()),
        }
    }
    v
}

fn build(text: &str, unit: f32) -> Reading {
    let parts = clauses(text);
    let mut s = StageObject::starter();
    (s.caster_base, s.porch) = (None, None);
    s.parts.clear();
    s.joints.clear();
    let mut notes = Vec::new();
    // The body: its sizes come from the first clause.
    let head = parts.first().cloned().unwrap_or_default();
    let hw = words(&head);
    let all = words(text);
    let name = all.iter().find(|x| BODIES.contains(&x.as_str())).cloned().unwrap_or("unit".into());
    s.name = match name.as_str() {
        "box" | "unit" | "structure" | "building" => "House unit".into(),
        n => format!("{}{}", n[..1].to_uppercase(), &n[1..]),
    };
    let d = &mut s.dimensions;
    let len = gen::lengths(&head, unit);
    match len.as_slice() {
        [] => {
            (d.width_m, d.depth_m, d.height_m) = (2.0, 1.5, 2.2);
            notes.push("No size given, so 2 m wide, 1.5 m deep and 2.2 m high".into());
        }
        [a] => {
            (d.width_m, d.depth_m, d.height_m) = (*a, *a, 2.2);
            notes.push("One size given, so it's square and 2.2 m high".into());
        }
        [a, b] => {
            (d.width_m, d.depth_m, d.height_m) = (*a, *b, 2.2);
            notes.push("No height given, so 2.2 m".into());
        }
        [a, b, c, ..] => {
            (d.width_m, d.depth_m, d.height_m) = (*a, *b, *c);
            if !has(&hw, &["wide", "high", "tall", "deep"]) {
                notes.push("Sizes read as width × depth × height".into());
            }
        }
    }
    // Sizes with labels, whatever order they're in.
    if has(&hw, &["wide", "high", "tall", "deep"]) {
        if let Ok(p) = gen::parse(&format!("a box {}", head.replace(&name, "")), &gen::ParseOptions { unit }) {
            let u = &p.recipe.units[0];
            (d.width_m, d.depth_m, d.height_m) = (u.w, u.d, u.h);
        }
    }
    if let Some(c) = colour(&hw) {
        s.surfaces.default = Some(SurfaceStyle::new(Material::PaintedWood, c));
    }
    let (mut roofed, mut hinged) = (false, Vec::new());
    for (i, c) in parts.iter().enumerate() {
        let w = words(c);
        let on = sides(&w);
        let at = on.first().copied().unwrap_or(CardinalSide::Front);
        let len = if i == 0 { Vec::new() } else { gen::lengths(c, unit) };
        if has(&w, &["porch", "veranda", "verandah"]) {
            s.porch = Some(PorchSpec { side: at, depth_m: len.first().copied().unwrap_or(0.9), width_m: None, column_count: 2, step_height_m: 0.15, include_in_roof_span: true, roof: None });
        }
        if has(&w, &["column", "columns", "post", "posts", "pillar", "pillars"]) {
            let n = count(&w);
            match &mut s.porch {
                Some(p) => p.column_count = n.unwrap_or(p.column_count.max(2)),
                None => {
                    for k in 0..n.unwrap_or(2) {
                        let id = s.add(NewPart::Column, at);
                        let gap = s.len(at) / (n.unwrap_or(2).max(2) - 1) as f32;
                        if let Some(p) = s.parts.iter_mut().find(|p| p.id == id) {
                            p.local_offset_m.x = -s.dimensions.width_m * 0.5 + gap * k as f32;
                        }
                    }
                }
            }
        }
        if has(&w, &["wheel", "wheels", "caster", "casters", "castor", "castors"]) {
            let n = count(&w).unwrap_or(4).clamp(3, 12);
            s.caster_base = Some(CasterBase { enabled: true, wheel_count: n, wheel_radius_m: 0.06, brakes_locked: false, travel_bounds: None });
        }
        let is_hinged = has(&w, &["hinged"]);
        if is_hinged {
            let where_ = if on.is_empty() { vec![CardinalSide::Left, CardinalSide::Right] } else { on.clone() };
            if on.is_empty() {
                notes.push("Hinged flats put on both sides".into());
            }
            for side in where_ {
                if let Some(k) = slot_of(&w, &s, side, &len) {
                    hinged.push(side);
                    s.swap_wall(side, k);
                }
            }
        } else if has(&w, &["arch", "archway"]) {
            if let Some(k) = slot_of(&w, &s, at, &len) {
                s.swap_wall(at, k);
            }
        } else if has(&w, &["open"]) && has(&w, &["front", "back", "left", "right", "side"]) {
            s.swap_wall(at, WallSlot::OpenSide);
        }
        let doors = has(&w, &["door", "doors"]);
        if (doors && !is_hinged) || has(&w, &["window", "windows"]) {
            let what = if doors { NewPart::Door } else if has(&w, &["sliding"]) { NewPart::SlidingWindow } else { NewPart::Window };
            let places = if on.is_empty() { vec![CardinalSide::Front] } else { on.clone() };
            for side in places {
                if hinged.contains(&side) {
                    return Reading::Ask(format!("The {} wall can't be hinged flats and have a {} too. Which should it be?", side.label(), if doors { "door" } else { "window" }));
                }
                let id = s.add(what, side);
                let p = s.parts.iter_mut().find(|p| p.id == id);
                if let Some(p) = p {
                    if let Some(x) = len.first() {
                        p.dimensions.width_m = *x;
                    }
                    if let Some(x) = len.get(1) {
                        p.dimensions.height_m = *x;
                    }
                    if let Some(c) = colour(&w) {
                        p.surface.set_rgb(c);
                    }
                }
            }
        }
        for (k, n) in [(NewPart::Drawer, "drawer"), (NewPart::Chandelier, "chandelier"), (NewPart::Sconce, "sconce"), (NewPart::Lamp, "lamp")] {
            if w.iter().any(|x| x.trim_end_matches('s') == n) {
                s.add(k, at);
            }
        }
        if has(&w, &["roof"]) {
            roofed = true;
            if let Some(k) = roof_style(&w) {
                (s.roof.active_style, s.roof.pitch_deg) = (k, k.usual_pitch());
            }
            if let Some(c) = colour(&w) {
                s.roof.cladding.set_rgb(c);
            }
        }
    }
    // Two things in one wall share it out.
    for side in CardinalSide::WALLS {
        let idx: Vec<usize> = s.parts.iter().enumerate().filter(|(_, p)| p.side == Some(side) && matches!(p.kind, ScenicPartKind::Door { .. } | ScenicPartKind::Window { .. })).map(|(i, _)| i).collect();
        if idx.len() > 1 {
            let each = s.len(side) / idx.len() as f32;
            for (k, i) in idx.iter().enumerate() {
                let p = &mut s.parts[*i];
                p.dimensions.width_m = p.dimensions.width_m.min(each * 0.8);
                p.local_offset_m.x = (k as f32 + 0.5 - idx.len() as f32 * 0.5) * each;
            }
        }
    }
    let known = roof_style(&all.iter().skip_while(|x| *x != "roof").cloned().collect::<Vec<_>>()).is_some();
    if !roofed || !known {
        let best = s.suggest_roofs().into_iter().next();
        if let Some(b) = best.filter(|_| !text.to_lowercase().contains("gable") && s.roof.active_style.same_kind(RoofStyle::GablePitched)) {
            (s.roof.active_style, s.roof.pitch_deg) = (b.style, b.style.usual_pitch());
            notes.push(format!("{} chosen: {}", b.style.label(), b.reason));
        }
    }
    s.refresh();
    Reading::Build(Box::new(s), notes)
}

/// "… on cue 27.5": the cue, and the rest of the words.
fn cue_in(text: &str) -> (Option<String>, String) {
    let parts: Vec<&str> = text.split_whitespace().collect();
    for i in 0..parts.len() {
        let w = parts[i].to_lowercase();
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        if !matches!(w, "cue" | "lx" | "q" | "lxq") {
            continue;
        }
        let Some(n) = parts.get(i + 1).map(|n| n.trim_matches(|c: char| !(c.is_alphanumeric() || c == '.')).trim_end_matches('.')) else { continue };
        if !n.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let from = if i > 0 && matches!(parts[i - 1].to_lowercase().as_str(), "on" | "at" | "for" | "in" | "with" | "cue") { i - 1 } else { i };
        let rest: Vec<&str> = parts[..from].iter().chain(&parts[i + 2..]).copied().collect();
        return (Some(n.to_string()), rest.join(" "));
    }
    (None, text.to_string())
}

fn order(text: &str, unit: f32, s: &StageObject) -> Option<Reading> {
    let (cue, rest) = cue_in(text);
    let low = rest.to_lowercase();
    let w = words(&low);
    if has(&w, &["fly"]) {
        let out = !has(&w, &["in", "down", "lower"]);
        let what: Vec<String> = w.into_iter().filter(|x| !matches!(x.as_str(), "fly" | "out" | "in" | "up" | "down" | "the" | "please" | "lower" | "raise")).collect();
        if what.is_empty() {
            return Some(Reading::Ask("Fly what? For example: fly out the stage cloth.".into()));
        }
        return Some(Reading::Fly { what: what.join(" "), out });
    }
    let mut steps = Vec::new();
    let mut verb = String::new();
    for c in clauses(&low) {
        // "swap the left wall with a door": "with" was cut; stitch it back by sense.
        let w = words(&c);
        if let Some(v) = w.iter().find(|x| VERBS.contains(&x.as_str()) || x.as_str() == "make" || x.as_str() == "put") {
            // "open" can describe a wall or a roof.
            if !(v == "open" && w[0] != "open" && matches!(verb.as_str(), "swap" | "replace" | "change" | "make")) {
                verb = v.clone();
            }
        }
        let len = gen::lengths(&c, unit);
        let on = sides(&w);
        match verb.as_str() {
            "swap" | "replace" | "change" | "make" | "put" | "add" if has(&w, &["roof"]) || (has(&words(&low), &["roof"]) && roof_style(&w).is_some()) => match roof_style(&w) {
                Some(k) => steps.push(Step::Roof(k)),
                None if colour(&w).is_some() => steps.push(Step::Paint(Target::Roof, colour(&w)?)),
                None if clauses(&low).len() > 1 => {}
                None => return Some(Reading::Ask("Which roof? Gable, hip, skillion, flat, barn, mansard, barrel, pagoda or pergola.".into())),
            },
            "add" => {
                let k = [("drawer", NewPart::Drawer), ("door", NewPart::Door), ("window", NewPart::Window), ("column", NewPart::Column), ("chandelier", NewPart::Chandelier), ("sconce", NewPart::Sconce), ("lamp", NewPart::Lamp)].into_iter().find(|(n, _)| w.iter().any(|x| x.trim_end_matches('s') == *n));
                // "add a sofa" isn't about a unit.
                let (_, k) = k?;
                let k = if k == NewPart::Window && has(&w, &["sliding"]) { NewPart::SlidingWindow } else { k };
                steps.push(Step::Add(k, on.first().copied().unwrap_or(CardinalSide::Front)));
            }
            "swap" | "replace" | "change" | "make" | "put" => {
                // What it becomes is after "for", "to" or "into".
                let cut = w.iter().position(|x| matches!(x.as_str(), "for" | "to" | "into" | "by" | "as"));
                let whole = words(&low);
                let side = sides(&w).first().copied().or_else(|| sides(&whole).first().copied());
                let becomes: Vec<String> = match cut {
                    Some(i) => w[i + 1..].to_vec(),
                    None => w.iter().filter(|x| !matches!(x.as_str(), "wall" | "front" | "back" | "left" | "right" | "the" | "side" | "swap" | "replace" | "change" | "make")).cloned().collect(),
                };
                if becomes.is_empty() {
                    continue;
                }
                let Some(side) = side.filter(|_| !matches!(sides(&whole).as_slice(), [_, _, ..] if has(&whole, &["side"]))) else {
                    return Some(Reading::Ask("Which wall: front, back, left or right?".into()));
                };
                match slot_of(&becomes, s, side, &len) {
                    Some(k) => steps.push(Step::Wall(side, k)),
                    None if colour(&w).is_some() => steps.push(Step::Paint(Target::Side(side), colour(&w)?)),
                    None => return Some(Reading::Ask(format!("Swap the {} wall for what? A door, window, archway, hinged flats, a solid flat or open.", side.label()))),
                }
            }
            "open" | "close" | "shut" => {
                let name = w.iter().find(|x| !matches!(x.as_str(), "open" | "close" | "shut" | "the" | "all" | "everything" | "it" | "to" | "degrees" | "by" | "please") && !x.starts_with(|c: char| c.is_ascii_digit())).cloned();
                let deg = w.iter().find_map(|x| x.trim_end_matches("deg").parse::<f32>().ok());
                steps.push(Step::Open(name, verb == "open", deg));
            }
            "lock" => steps.push(Step::Brakes(true)),
            "unlock" | "release" => steps.push(Step::Brakes(false)),
            "roll" | "move" | "push" | "slide" => {
                let d = len.first().copied().unwrap_or(1.0);
                let stage = has(&w, &["stage"]) && has(&w, &["left", "right"]);
                // Stage left is the audience's right.
                let x = if has(&w, &["left", "sl"]) { -1.0 } else if has(&w, &["right", "sr"]) { 1.0 } else { 0.0 } * if stage { -1.0 } else { 1.0 };
                let x = if has(&w, &["sl"]) { 1.0 } else if has(&w, &["sr"]) { -1.0 } else { x };
                let z = if has(&w, &["upstage", "back", "up"]) { -1.0 } else if has(&w, &["downstage", "forward", "forwards", "front", "down"]) { 1.0 } else { 0.0 };
                if x == 0.0 && z == 0.0 {
                    return Some(Reading::Ask("Roll it which way: upstage, downstage, stage left or stage right?".into()));
                }
                steps.push(Step::Roll(x * d, z * d));
            }
            "turn" | "rotate" | "spin" => {
                let deg = w.iter().find_map(|x| x.trim_end_matches("deg").parse::<f32>().ok()).unwrap_or(if has(&w, &["round", "around"]) { 180.0 } else { 90.0 });
                steps.push(Step::Turn(if has(&w, &["left", "anticlockwise", "counterclockwise"]) { -deg } else { deg }));
            }
            "paint" | "colour" | "color" => {
                let Some(c) = colour(&w) else { return Some(Reading::Ask("Paint it what colour?".into())) };
                let t = if has(&w, &["roof"]) {
                    Target::Roof
                } else if has(&w, &["door", "doors"]) {
                    Target::Doors
                } else {
                    on.first().map(|s| Target::Side(*s)).unwrap_or(Target::All)
                };
                steps.push(Step::Paint(t, c));
            }
            _ => {}
        }
    }
    (!steps.is_empty()).then_some(Reading::Order(steps, cue))
}

/// Do the steps to a unit. Returns how far it rolls and turns, or why it can't.
pub fn apply(s: &mut StageObject, steps: &[Step]) -> Result<(f32, f32, f32), String> {
    let (mut x, mut z, mut turn) = (0.0, 0.0, 0.0);
    for k in steps {
        match k {
            Step::Wall(side, slot) => s.swap_wall(*side, *slot),
            Step::Roof(r) => (s.roof.active_style, s.roof.pitch_deg) = (*r, r.usual_pitch()),
            Step::Open(name, open, deg) => {
                let key = name.as_deref().map(|n| n.trim_end_matches('s').to_string());
                let mut hit = 0;
                for j in &mut s.joints {
                    if key.as_ref().map(|n| j.label.to_lowercase().contains(n)).unwrap_or(true) {
                        let v = if *open { deg.unwrap_or(j.open_value) } else { j.closed_value };
                        j.set(v);
                        hit += 1;
                    }
                }
                if hit == 0 {
                    let all: Vec<&str> = s.joints.iter().map(|j| j.label.as_str()).collect();
                    return Err(format!("There's no “{}” to move on it. It has: {}.", name.clone().unwrap_or_default(), if all.is_empty() { "no moving parts".into() } else { all.join(", ") }));
                }
            }
            Step::Brakes(on) => match s.caster_base.as_mut().filter(|c| c.enabled) {
                Some(c) => c.brakes_locked = *on,
                None => return Err("It isn't on wheels, so it has no brakes.".into()),
            },
            Step::Roll(a, b) => {
                if s.brakes_on() {
                    return Err("Its brakes are on. Release them first.".into());
                }
                (x, z) = (x + a, z + b);
            }
            Step::Turn(d) => turn += d,
            Step::Paint(t, c) => match t {
                Target::Roof => s.roof.cladding.set_rgb(*c),
                Target::Side(side) => {
                    let mut f = s.surfaces.side(*side).or(s.surfaces.default.as_ref()).cloned().unwrap_or(SurfaceStyle::new(Material::PaintedWood, *c));
                    f.set_rgb(*c);
                    s.surfaces.set_side(*side, Some(f));
                }
                Target::Doors => s.parts.iter_mut().filter(|p| matches!(p.kind, ScenicPartKind::Door { .. })).for_each(|p| p.surface.set_rgb(*c)),
                Target::All => s.surfaces.default = Some(SurfaceStyle::new(Material::PaintedWood, *c)),
            },
            Step::Add(k, side) => {
                s.add(*k, *side);
            }
        }
    }
    Ok((x, z, turn))
}

impl App {
    /// The unit an order is about: the selected one, or the only one.
    fn ordered_unit(&self) -> Result<usize, String> {
        let st = self.state();
        let all: Vec<usize> = (0..st.pieces.len()).filter(|i| st.pieces[*i].structure.is_some()).collect();
        let sel = self.sel.checked_sub(OBJ_PIECE).map(|i| i as usize).filter(|i| all.contains(i));
        match (sel, all.as_slice()) {
            (Some(i), _) => Ok(i),
            (_, [i]) => Ok(*i),
            (_, []) => Err("There's nothing on the stage to change yet. Describe a unit first, such as: a box 2m x 1.5m x 2m with a front door, a porch and caster wheels.".into()),
            _ => Err(format!("Which one? Click it first: {}.", all.iter().map(|i| st.pieces[*i].name.as_str()).collect::<Vec<_>>().join(", "))),
        }
    }

    /// Do what some words say.
    pub fn stage_words(&mut self, text: &str, now: f64) {
        let unit = if self.feet { 0.3048 } else { 1.0 };
        let base = self.ordered_unit().ok().and_then(|i| self.state().pieces[i].structure.as_deref().cloned()).unwrap_or_else(StageObject::starter);
        match read(text, unit, &base) {
            None => {}
            Some(Reading::Ask(q)) => self.notify(q, now),
            Some(Reading::Build(s, notes)) => {
                self.add_unit(*s, now);
                if !notes.is_empty() {
                    self.notify(format!("Built. {}", notes.join(". ")), now);
                }
            }
            Some(Reading::Fly { what, out }) => self.fly_words(&what, out, now),
            Some(Reading::Order(steps, cue)) => {
                let i = match self.ordered_unit() {
                    Ok(i) => i,
                    Err(q) => return self.notify(q, now),
                };
                let cue_id = match &cue {
                    Some(n) => match self.project.workspace.find_number(n) {
                        Some(c) => Some((c.id.to_string(), c.label())),
                        None => return self.notify(format!("There's no cue {n} yet. Which cue should it be?"), now),
                    },
                    None => None,
                };
                let mut p = self.state().pieces[i].clone();
                let Some(mut s) = p.structure.as_deref().cloned() else { return };
                let (x, z, turn) = match apply(&mut s, &steps) {
                    Ok(v) => v,
                    Err(e) => return self.notify(e, now),
                };
                let name = p.name.clone();
                s.refresh();
                let at = structbuild::root_of(&p);
                let rot = p.rot + turn;
                structbuild::stand(&mut p, s, Vec3 { x: at.x + x, z: at.z + z, ..at }, rot);
                self.history.commit(&self.project, "the last change");
                match cue_id {
                    Some((id, label)) => {
                        let t = structcue::record(&p, &id);
                        self.project.structure_cues.retain(|c| !(c.cue_id == id && c.structure_id == t.structure_id));
                        self.project.structure_cues.push(t);
                        self.notify(format!("{name} will do that on {label}"), now);
                    }
                    None => {
                        self.state_mut().pieces[i] = p;
                        self.sel = OBJ_PIECE + i as u32;
                        self.notify(format!("{name}: done"), now);
                    }
                }
            }
        }
    }

    /// "fly out the gauze".
    fn fly_words(&mut self, what: &str, out: bool, now: f64) {
        let key = what.trim_end_matches('s').to_string();
        let hits: Vec<usize> = self.state().battens.iter().enumerate().filter(|(_, b)| b.name.to_lowercase().contains(&key) || b.kind.label().to_lowercase().contains(&key)).map(|(i, _)| i).collect();
        match hits.as_slice() {
            [] => {
                let all: Vec<String> = self.state().battens.iter().map(|b| b.name.clone()).collect();
                self.notify(format!("There's no “{what}” to fly. There is: {}.", all.join(", ")), now);
            }
            [_, _, ..] if !what.ends_with('s') => {
                let all: Vec<&str> = hits.iter().map(|i| self.state().battens[*i].name.as_str()).collect();
                let q = format!("Which one? {}", all.join(", "));
                self.notify(q, now);
            }
            _ => {
                let max = self.project.venue.max_trim();
                for i in hits {
                    let b = &mut self.state_mut().battens[i];
                    b.height = if out { max } else { b.in_trim().min(max) };
                }
                self.notify(format!("Flying {} the {what}", if out { "out" } else { "in" }), now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(t: &str) -> StageObject {
        match read(t, 1.0, &StageObject::starter()) {
            Some(Reading::Build(s, _)) => *s,
            x => panic!("{t}: {x:?}"),
        }
    }
    fn steps(t: &str) -> (Vec<Step>, Option<String>) {
        match read(t, 1.0, &StageObject::starter()) {
            Some(Reading::Order(s, c)) => (s, c),
            x => panic!("{t}: {x:?}"),
        }
    }

    #[test]
    fn a_compound_unit_becomes_one_object() {
        let s = built("a box 2m x 1.5m x 2m with a front door, a porch with columns and roof, hinged side flats, and caster wheels");
        let d = s.dimensions;
        assert!((d.width_m - 2.0).abs() < 1e-3 && (d.depth_m - 1.5).abs() < 1e-3 && (d.height_m - 2.0).abs() < 1e-3);
        assert!(matches!(s.slot(CardinalSide::Front), WallSlot::Doorway { .. }));
        for side in [CardinalSide::Left, CardinalSide::Right] {
            assert!(matches!(s.slot(side), WallSlot::HingedFlats { .. }), "{}", side.label());
        }
        let p = s.porch.as_ref().expect("a porch");
        assert!(p.include_in_roof_span && p.column_count == 2);
        assert!(s.caster_base.is_some());
        assert_eq!(s.joints.len(), 5, "a door and two flats a side");
        // Imperial, and other sizes.
        let s = built("a hut 6ft x 4ft x 8ft on wheels with a blue door on the left and a red hip roof");
        assert!((s.dimensions.width_m - 1.8288).abs() < 1e-3 && (s.dimensions.height_m - 2.4384).abs() < 1e-3);
        assert!(s.roof.active_style.same_kind(RoofStyle::HipOrPyramid));
        assert!(matches!(s.slot(CardinalSide::Left), WallSlot::Doorway { .. }));
        assert!(built("a barn with a porch").roof.active_style.same_kind(RoofStyle::GambrelBarn), "suggested");
        assert!((built("a box 200cm x 1500mm x 2m with a porch").dimensions.depth_m - 1.5).abs() < 1e-3);
    }

    #[test]
    fn ordinary_objects_are_left_to_text_to_object() {
        for t in ["a box 1m x 2m with a door in the front and a house style triangular roof", "a curved wall 4m wide", "a wall with two windows", "add a sofa", "an oak tree 3m tall"] {
            assert!(read(t, 1.0, &StageObject::starter()).is_none(), "{t}");
        }
        for e in gen::keywords::EXAMPLES {
            assert!(read(e, 1.0, &StageObject::starter()).is_none(), "{e}");
        }
    }

    #[test]
    fn orders_are_understood() {
        assert!(matches!(steps("swap the left wall for hinged flats").0[0], Step::Wall(CardinalSide::Left, WallSlot::HingedFlats { .. })));
        assert!(matches!(steps("replace the back wall with a window").0[..], [Step::Wall(CardinalSide::Back, WallSlot::Window { .. })]));
        assert!(matches!(steps("change the right wall to an archway").0[0], Step::Wall(CardinalSide::Right, WallSlot::ArchOpening { .. })));
        assert_eq!(steps("change the roof to a pagoda").0, vec![Step::Roof(RoofStyle::CurvedPagoda)]);
        assert_eq!(steps("unlock the brakes and roll 2m stage left").0, vec![Step::Brakes(false), Step::Roll(2.0, 0.0)]);
        assert_eq!(steps("turn it 90").0, vec![Step::Turn(90.0)]);
        let (s, c) = steps("open the door on Lx 27.5");
        assert_eq!((s, c.as_deref()), (vec![Step::Open(Some("door".into()), true, None)], Some("27.5")));
        assert_eq!(steps("on cue 102b, close everything").1.as_deref(), Some("102b"));
        assert!(matches!(steps("paint the roof blue").0[0], Step::Paint(Target::Roof, _)));
        assert!(matches!(read("fly out the gauze", 1.0, &StageObject::starter()), Some(Reading::Fly { out: true, .. })));
    }

    #[test]
    fn it_only_asks_when_it_has_to() {
        for t in ["swap the wall for a door", "roll it 2m", "paint the front", "a box 2m x 2m x 2m with hinged left flats and a door on the left"] {
            assert!(matches!(read(t, 1.0, &StageObject::starter()), Some(Reading::Ask(_))), "{t}");
        }
    }

    #[test]
    fn steps_change_the_unit() {
        let mut s = StageObject::starter();
        let (x, _, turn) = apply(&mut s, &steps("swap the back wall for a sliding window, change the roof to a mansard, roll 1m right and turn 45").0).unwrap();
        assert!(x == 1.0 && turn == 45.0);
        assert!(matches!(s.slot(CardinalSide::Back), WallSlot::Window { sliding: true, .. }) && s.roof.active_style == RoofStyle::Mansard);
        apply(&mut s, &[Step::Open(Some("door".into()), true, None)]).unwrap();
        assert!(s.joints.iter().any(|j| j.label == "Door" && j.current_value == 90.0));
        apply(&mut s, &[Step::Brakes(true)]).unwrap();
        assert!(apply(&mut s, &[Step::Roll(1.0, 0.0)]).is_err(), "the brakes hold it");
        assert!(apply(&mut s, &[Step::Open(Some("hatch".into()), true, None)]).is_err());
    }
}
