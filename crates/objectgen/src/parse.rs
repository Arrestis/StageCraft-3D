// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Plain English to a recipe, offline.
//!
//! The words are read left to right. *Nouns* (box, door, roof…) start something; *describing
//! words* (sizes, colours, "front"…) belong to the noun they sit next to: the one after them
//! ("a red door"), or the one before ("a door in the front"). Words that join ("with", "and",
//! commas) end a phrase. Anything not understood is listed, never guessed at.

use crate::draft::{DOpen, Draft, Mod, Target};
use crate::items::{items, It};
use crate::kinds::{Base, Style};
use crate::lexicon::{find, Cat, TERMS};
use crate::recipe::*;
use crate::shape::make_unit;
use crate::vocab::{Dim, Flag, K};

#[derive(Clone, Copy, Debug)]
pub struct ParseOptions {
    /// Metres per unit for sizes written without one (1 = metres, 0.3048 = feet).
    pub unit: f32,
}

impl Default for ParseOptions {
    fn default() -> Self {
        ParseOptions { unit: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub recipe: Recipe,
    /// Words that weren't understood.
    pub ignored: Vec<String>,
    /// Choices made and changes needed, in plain words.
    pub notes: Vec<String>,
}

/// Turn a description into a recipe.
pub fn parse(text: &str, opt: &ParseOptions) -> Result<Parsed, String> {
    let its = items(text, opt.unit);
    if its.is_empty() {
        return Err("Type what you want to build – for example: a box 1m x 2m with a door in the front and a house style triangular roof.".into());
    }
    let mut rd = Reader { its: &its, d: Draft::new(), ignored: Vec::new(), noun: false, article: false, the: false, open_word: false, skip_to: 0 };
    for i in 0..its.len() {
        if i >= rd.skip_to {
            rd.read(i);
        }
    }
    rd.d.flush();
    let Reader { d: draft, ignored, .. } = rd;
    if draft.units.is_empty() {
        let hint = "Start with a shape such as box, wall, platform, stairs, column or arch (see Build Keywords).";
        return Err(if ignored.is_empty() { format!("That doesn't name anything to build yet. {hint}") } else { format!("I don't know how to build “{}”. {hint}", ignored.join(", ")) });
    }
    let mut notes = Vec::new();
    let mut mirror = [false; 3];
    for u in &draft.units {
        for k in 0..3 {
            mirror[k] ^= u.mirror[k];
        }
    }
    let mut recipe = Recipe { prompt: text.trim().to_string(), name: String::new(), spot: draft.spot, units: assemble(&draft, &mut notes), mirror };
    // Stairs on their own, mirrored left to right, simply turn the other way.
    if recipe.mirror[0] && recipe.units.len() == 1 && recipe.units[0].has_turn() {
        recipe.mirror[0] = false;
        recipe.units[0].turn_left = !recipe.units[0].turn_left;
        recipe.units[0].rail_side = match recipe.units[0].rail_side {
            RailSide::Left => RailSide::Right,
            RailSide::Right => RailSide::Left,
            s => s,
        };
    }
    for (i, u) in recipe.units.iter_mut().enumerate() {
        u.seed = seed(&recipe.prompt).wrapping_add(i as u32 * 7919);
    }
    notes.extend(recipe.fit());
    // Several openings on one wall share it out.
    if draft.units.iter().flat_map(|u| &u.openings).all(|o| o.x.is_none()) {
        for u in recipe.units.iter_mut().filter(|u| u.base == Base::Box) {
            for f in Face::WALLS {
                u.spread_openings(f);
            }
        }
    }
    for u in recipe.units.iter_mut().filter(|u| u.base.is_wall() && u.openings.iter().all(|o| o.x == 0.0)) {
        u.spread_openings(Face::Front);
    }
    recipe.fit();
    recipe.name = recipe.auto_name();
    Ok(Parsed { recipe, ignored, notes })
}

/// A number that is always the same for the same words, so the same tree grows again.
fn seed(s: &str) -> u32 {
    s.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) & 0xFFFF
}

/// The number of a thing in the lexicon.
fn term(word: &str) -> usize {
    find(word).unwrap_or(0)
}

/// What two names side by side mean.
enum Pair {
    /// "ivy wall": the first is what the second is made of.
    Finish(FinishKind),
    /// "box wall": the second is the thing.
    Second,
    /// "cyclorama backdrop": the first says it all.
    First,
}

fn pair(a: usize, b: usize) -> Pair {
    let (x, y) = (&TERMS[a], &TERMS[b]);
    if x.base == Base::Curtain && x.style == Style::Plain && y.cat != Cat::Drops {
        return Pair::Finish(FinishKind::Curtain);
    }
    match (x.cat, y.cat) {
        (Cat::Drops, Cat::Drops) if matches!(x.words[0], "backdrop" | "curtain") && y.style != Style::Plain => Pair::Second,
        (Cat::Drops, Cat::Drops) | (Cat::Furniture, Cat::Furniture) => Pair::First,
        (Cat::Nature, Cat::Nature) => Pair::First,
        (Cat::Nature, _) if x.base == Base::Hedge => Pair::First,
        (Cat::Nature, _) => Pair::Finish(match x.base {
            Base::Rock | Base::Cliff => FinishKind::Stone,
            Base::Log | Base::Stump => FinishKind::Timber,
            _ => FinishKind::Foliage,
        }),
        (_, _) => Pair::Second,
    }
}

struct Reader<'a> {
    its: &'a [It],
    d: Draft,
    ignored: Vec<String>,
    // The phrase being read: seen its noun? an "a" since then? is the next noun "the …"?
    noun: bool,
    article: bool,
    the: bool,
    /// "open" was just read.
    open_word: bool,
    skip_to: usize,
}

impl Reader<'_> {
    fn ignore(&mut self, w: &str) {
        if !self.ignored.iter().any(|x| x == w) {
            self.ignored.push(w.to_string());
        }
    }

    fn read(&mut self, i: usize) {
        let its = self.its;
        let end = its[i..].iter().position(It::is_break).map(|k| i + k).unwrap_or(its.len());
        let next = (i + 1..end).find(|k| its[*k].is_noun());
        // Only describing words between here and the next noun?
        let touching = next.map(|n| its[i + 1..n].iter().all(|x| !matches!(x, It::Kw(K::Fill | K::The | K::Article | K::Face(_), _)))).unwrap_or(false);
        let mut mods: Vec<Mod> = Vec::new();
        let mut adjective = false;
        // Two names side by side, like "ivy wall" or "cyclorama backdrop".
        if let (It::Kw(K::Thing(a), _), Some(It::Kw(k, _))) = (&its[i], its.get(i + 1)) {
            let what = match k {
                K::Thing(b) => Some(pair(*a, *b)),
                K::Walls | K::Roof | K::Open(_) => Some(pair(*a, term("wall"))).filter(|p| matches!(p, Pair::Finish(_))),
                _ => None,
            };
            match what {
                Some(Pair::Finish(f)) => {
                    self.d.pend.push(Mod::Mat(f));
                    return;
                }
                Some(Pair::Second) => return,
                Some(Pair::First) => self.skip_to = i + 2,
                None => {}
            }
        }
        match &its[i] {
            It::Unknown(w) => self.ignore(w),
            It::Sizes(s) => mods.push(Mod::Sizes(s.clone())),
            It::Dim(d, x) => mods.push(Mod::Dim(*d, *x)),
            It::Deg(x) => mods.push(Mod::Deg(*x)),
            It::FaceX(f, s) => mods.extend([Mod::Faces(vec![*f]), Mod::X(*s)]),
            It::Num(n) => self.number(i, *n, next),
            It::Kw(k, w) => match *k {
                K::Mat(_) | K::Color(_) | K::Shade(_) | K::RoofAdj(_) | K::Flag(_) | K::Style(_) => {
                    adjective = true;
                    mods.push(match *k {
                        K::Mat(m) => Mod::Mat(m),
                        K::Color(c) => Mod::Color(c),
                        K::Shade(s) => Mod::Shade(s),
                        K::RoofAdj(r) => Mod::Roof(r),
                        K::Flag(f) => Mod::Flag(f),
                        K::Style(s) => Mod::Style(s),
                        _ => return,
                    });
                }
                K::Spot(x, z) => {
                    let whole = match self.d.cur {
                        Target::None => true,
                        Target::Unit(0) => self.d.units.len() == 1,
                        _ => false,
                    };
                    if whole {
                        // "a tree upstage left": where it stands on the stage.
                        self.d.spot = Some((x, z));
                    } else {
                        let side = match (x, z) {
                            (_, 1) => Some(Face::Front),
                            (_, -1) => Some(Face::Back),
                            (1, _) => Some(Face::Right),
                            (-1, _) => Some(Face::Left),
                            _ => None,
                        };
                        if std::mem::take(&mut self.open_word) {
                            if let Some(u) = self.d.cur_unit() {
                                self.d.apply(Mod::OpenFaces(side.into_iter().collect()), Target::Unit(u));
                            }
                        } else {
                            mods.extend(side.map(|f| Mod::Faces(vec![f])));
                            if z != 0 && x != 0 {
                                mods.push(Mod::X(x as f32));
                            }
                        }
                    }
                }
                K::OpenWord if matches!(its.get(i + 1), Some(It::Kw(K::Open(OpeningKind::Door), _))) => {
                    adjective = true;
                    mods.push(Mod::Flag(Flag::Ajar));
                }
                K::OpenWord => self.open_word = true,
                K::Face(_) | K::BothSides | K::AllSides | K::Top => mods.extend(self.faces(i, k)),
                K::Centre => mods.push(Mod::X(0.0)),
                K::OnTop => mods.push(Mod::Place(Place::OnTop)),
                K::Corners => mods.push(Mod::Place(Place::Corners)),
                K::Break => {
                    self.d.flush();
                    for u in self.d.units.iter_mut() {
                        u.rail_just = false;
                    }
                    (self.noun, self.article, self.the) = (false, false, false);
                }
                K::Article => (self.article, self.the) = (true, false),
                K::The => self.the = true,
                K::Treads if self.d.units.is_empty() => {
                    if self.start(&K::Thing(term("stairs"))) {
                        self.d.flush();
                        self.noun = true;
                    }
                }
                K::Fill | K::Treads => {}
                // A size word with no size.
                K::Dim(d) => {
                    let flag = match d {
                        Dim::Arc => Some(Flag::Curved),
                        Dim::H => Some(Flag::Tall),
                        Dim::W | Dim::Long | Dim::D => Some(Flag::Wide),
                        Dim::Hang if matches!(self.d.cur, Target::Open(..)) => Some(Flag::Frame),
                        _ => None,
                    };
                    adjective = flag.is_some();
                    match (flag, d) {
                        (Some(f), _) => mods.push(Mod::Flag(f)),
                        (None, Dim::Overhang) => mods.push(Mod::Dim(d, 0.3)),
                        (None, Dim::Reveal) => mods.push(Mod::Dim(d, 0.25)),
                        (None, Dim::Sill | Dim::Hang | Dim::Chord | Dim::Radius) => {}
                        _ => self.ignore(w),
                    }
                }
                K::Thing(_) | K::Open(_) | K::Roof | K::Walls | K::Shutters => {
                    if self.start(k) {
                        self.d.flush();
                        (self.noun, self.article) = (true, false);
                    }
                    self.the = false;
                }
            },
        }
        // Describing words go with the noun before them, unless they lead up to the next one.
        for m in mods {
            if !self.noun || (next.is_some() && (self.article || (adjective && touching))) {
                self.d.pend.push(m);
            } else {
                let t = self.d.cur;
                self.d.apply(m, t);
            }
        }
    }

    /// A number with no unit: how many, or how many treads.
    fn number(&mut self, i: usize, n: f32, next: Option<usize>) {
        let its = self.its;
        let k = n.round().clamp(0.0, 60.0) as u32;
        let treads_word = matches!(its.get(i + 1), Some(It::Kw(K::Treads, _)));
        let steps_word = next.filter(|n| matches!(its[*n], It::Kw(K::Thing(t), _) if TERMS[t].base == Base::Stairs));
        let have_stairs = self.d.units.last().map(|u| u.base == Base::Stairs || u.base.leads_round()).unwrap_or(false);
        if k >= 1 && (treads_word || steps_word.is_some()) {
            if !have_stairs {
                // "5 steps": one flight with five treads.
                self.d.start(term("steps"));
            }
            self.noun = true;
            self.d.flush();
            let u = self.d.units.len() - 1;
            self.d.units[u].treads = Some(k);
            self.d.cur = Target::Unit(u);
            self.skip_to = if treads_word { i + 2 } else { steps_word.unwrap_or(i) + 1 };
            // Describing words in between ("5 wooden steps").
            for x in &its[i + 1..self.skip_to.min(its.len())] {
                match x {
                    It::Kw(K::Mat(m), _) => self.d.apply(Mod::Mat(*m), Target::Unit(u)),
                    It::Kw(K::Color(c), _) => self.d.apply(Mod::Color(*c), Target::Unit(u)),
                    _ => {}
                }
            }
        } else if next.is_some() && k >= 1 {
            self.article = true;
            self.the = false;
            self.d.pend.push(Mod::Count(k.min(24)));
        } else {
            self.ignore(&if n.fract() == 0.0 { format!("{n:.0}") } else { n.to_string() });
        }
    }

    /// "front", "both sides", "top"…
    fn faces(&mut self, i: usize, k: &K) -> Option<Mod> {
        let faces = match k {
            K::Face(f) => vec![*f],
            K::BothSides => vec![Face::Left, Face::Right],
            K::AllSides => Face::WALLS.to_vec(),
            _ => vec![Face::Top],
        };
        // "a triangular top" is a roof: the word before already asked for it.
        if *k == K::Top && i > 0 && matches!(self.its[i - 1], It::Kw(K::RoofAdj(_), _)) {
            return None;
        }
        if std::mem::take(&mut self.open_word) {
            match self.d.cur_unit() {
                Some(u) => {
                    self.d.flush();
                    self.d.apply(Mod::OpenFaces(faces), Target::Unit(u));
                    self.d.cur = Target::Unit(u);
                }
                None => self.d.pend.push(Mod::OpenFaces(faces)),
            }
            return None;
        }
        Some(Mod::Faces(faces))
    }

    /// A noun. Returns false if it only refers to something already there ("the wall").
    fn start(&mut self, k: &K) -> bool {
        let d = &mut self.d;
        match *k {
            K::Walls => {
                if d.units.is_empty() {
                    d.start(term("wall"));
                } else {
                    let u = d.walled();
                    d.cur = Target::Unit(u);
                }
            }
            K::Thing(t) => {
                let (base, label, style) = (TERMS[t].base, TERMS[t].label, TERMS[t].style);
                let known = d.units.iter().any(|u| u.base == base && u.label == label) || (base == Base::Wall && !d.units.is_empty());
                if self.the && known {
                    return false;
                }
                if base == Base::Frame && label == "Frame" && matches!(d.cur, Target::Open(..)) {
                    // "a door with a frame"
                    let t = d.cur;
                    d.apply(Mod::Flag(Flag::Frame), t);
                } else if base == Base::Arch && style != Style::Grand && d.units.iter().any(|u| u.base.has_walls()) {
                    // "a wall with an arch": cut into it.
                    let u = d.walled();
                    let mut o = DOpen::new(OpeningKind::Doorway);
                    o.arched = true;
                    d.cut(u, o);
                } else if base == Base::Curtain && style == Style::Plain && d.units.iter().any(|u| u.base.has_walls()) {
                    if let Target::Open(u, j) = d.cur {
                        // "a doorway with a curtain"
                        if d.units[u].openings[j].kind == OpeningKind::Doorway {
                            d.units[u].openings[j].kind = OpeningKind::Curtain;
                            return true;
                        }
                    }
                    let u = d.walled();
                    d.cut(u, DOpen::new(OpeningKind::Curtain));
                } else if base == Base::Rail && d.units.last().map(|u| matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs | Base::Balcony)).unwrap_or(false) {
                    // "stairs with handrails", "banisters on both sides"
                    let u = d.units.len() - 1;
                    d.units[u].rail = true;
                    d.units[u].rail_just = true;
                    if style == Style::Plain && d.units[u].rail_style.is_none() {
                        // Balustrades and banisters are turned; handrails and railings plain.
                        d.units[u].rail_style = Some(RailStyle::Turned);
                    }
                    d.cur = Target::Unit(u);
                } else if base == Base::Wall && matches!(style, Style::HingedFlat | Style::BiParting) && d.units.iter().any(|u| u.base == Base::Box) {
                    // "a box with two hinged flats in the front": doors made of flats.
                    let u = d.units.iter().rposition(|u| u.base == Base::Box).unwrap_or(0);
                    d.cut(u, DOpen::new(OpeningKind::FlatDoors));
                } else {
                    d.start(t);
                }
            }
            K::Shutters => {
                // On the latest window, or a window of their own.
                if let Target::Open(u, j) = d.cur {
                    d.units[u].openings[j].shutters = true;
                } else if let Some((u, j)) = d.units.iter().enumerate().rev().find_map(|(u, x)| x.openings.iter().rposition(|o| o.kind == OpeningKind::Window).map(|j| (u, j))) {
                    d.units[u].openings[j].shutters = true;
                    d.cur = Target::Open(u, j);
                } else {
                    let u = d.walled();
                    let mut o = DOpen::new(OpeningKind::Window);
                    o.shutters = true;
                    d.cut(u, o);
                }
            }
            K::Open(kind) => {
                if self.the && d.units.iter().any(|u| u.openings.iter().any(|o| o.kind == kind)) {
                    return false;
                }
                let u = d.walled();
                d.cut(u, DOpen::new(kind));
            }
            K::Roof => {
                if d.units.is_empty() {
                    d.start(term("box"));
                }
                let last = d.units.len() - 1;
                let u = if d.units[last].base.takes_roof() { last } else { d.units.iter().position(|u| u.base.takes_roof()).unwrap_or(last) };
                d.units[u].roof.get_or_insert_with(Default::default);
                d.cur = Target::Roof(u);
            }
            _ => return false,
        }
        true
    }
}

/// Put the parts together: where each goes, and steps as high as what they lead up to.
fn assemble(draft: &Draft, notes: &mut Vec<String>) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    for (i, d) in draft.units.iter().enumerate() {
        let (mut u, rise) = make_unit(d, notes);
        if let (Some(m), Some(rf)) = (rise, u.roof.as_mut()) {
            // "a roof 60cm high": work out how steep that is.
            let run = match rf.kind {
                RoofKind::Sloped => u.d,
                RoofKind::Gable => u.w * 0.5,
                _ => u.w.min(u.d) * 0.5,
            };
            rf.pitch = (m / run.max(0.01)).atan().to_degrees();
        }
        if i == 0 {
            units.push(u);
            continue;
        }
        // Plants with a flat, a box or stairs: set dressing on it, unless told where to go.
        let dressable = matches!(units[0].base, Base::Box | Base::Wall | Base::Stairs | Base::CurvedStairs | Base::SpiralStairs);
        if dressable && d.places.is_empty() {
            let dr = &mut units[0].dressing;
            let taken = match d.base {
                Base::PottedPlant | Base::Flowers if d.label != "Window box" => {
                    dr.potted = true;
                    true
                }
                Base::Vine | Base::HangingFoliage => {
                    dr.ivy = true;
                    true
                }
                Base::Fern | Base::Bush => {
                    dr.ferns = true;
                    true
                }
                _ => false,
            };
            if taken {
                continue;
            }
        }
        let m = &units[0];
        let (mw, mh, mbase) = (m.w, m.h, m.base);
        fit_to(&mut u, d, mw, mh, mbase);
        let leads = d.base.leads() || d.base == Base::CurvedStairs;
        let s = &d.sizes;
        let no_height = s.get(Dim::H).is_none() && s.plain.is_empty();
        let no_depth = s.get(Dim::D).is_none() && s.get(Dim::Long).is_none();
        if leads && no_height && !units[0].base.leads() && units[0].h <= 3.0 {
            // Steps up to something are as high as it is.
            u.h = units[0].h;
            if d.base != Base::Ramp {
                u.treads = d.treads.unwrap_or((u.h / 0.18).round().max(1.0) as u32).max(1);
                if d.base == Base::CurvedStairs {
                    u.d = crate::shape::stair_radius(u.w, u.treads, u.arc);
                } else if no_depth {
                    u.d = u.treads as f32 * 0.28;
                }
            } else if no_depth {
                u.d = (u.h * 4.0).max(0.6);
            }
        }
        let mut places = d.places.clone();
        if places.contains(&Place::Corners) {
            places = vec![Place::Corners];
        } else if places.contains(&Place::OnTop) {
            places = vec![Place::OnTop];
        } else if places.is_empty() {
            // Steps and ramps lead up to the front unless told otherwise, and so on.
            places.push(u.usual_place(mbase));
        }
        places.dedup();
        for p in places {
            let mut x = u.clone();
            x.place = p;
            if p == Place::OnTop && x.feature.ends_with("roof") {
                // "a house with a mansard roof": instead of its own roof, and as big as it is.
                units[0].roof = None;
                if d.sizes.plain.is_empty() && d.sizes.get(Dim::W).is_none() {
                    (x.w, x.d) = (units[0].w + 0.3, units[0].d.max(0.6) + 0.3);
                }
            }
            units.push(x);
        }
    }
    // Stairs you could fall off get handrails.
    for u in units.iter_mut() {
        if matches!(u.base, Base::Stairs | Base::CurvedStairs) && u.h > 0.75 {
            u.rail = true;
        }
    }
    units
}

/// Size an extra part to suit the main one, where no size was given.
fn fit_to(u: &mut Unit, d: &crate::draft::DUnit, mw: f32, mh: f32, main: Base) {
    let free = d.sizes.plain.is_empty();
    let no = |k: Dim| free && d.sizes.get(k).is_none();
    let (no_w, no_h) = (no(Dim::W) && no(Dim::Across) && no(Dim::Long) && no(Dim::Radius), no(Dim::H));
    match u.base {
        Base::Vine if main.is_thin() || main.has_walls() => {
            if no_w {
                u.w = mw * if matches!(main, Base::Arch | Base::Frame) { 0.22 } else { 0.6 };
            }
            if no_h {
                u.h = mh * 0.85;
            }
        }
        Base::Curtain | Base::Backdrop | Base::Border if matches!(main, Base::Arch | Base::Frame) => {
            if no_w {
                u.w = mw * 0.9;
            }
            if no_h {
                u.h = if u.base == Base::Border { mh * 0.2 } else { mh * 0.9 };
            }
            if u.base == Base::Border {
                u.hang = mh * 0.95 - u.h;
            }
        }
        Base::Dome if no_w => {
            let k = mw / u.w.max(0.01);
            (u.w, u.d, u.h) = (mw, mw, u.h * k);
        }
        Base::Rail | Base::Beam if no_w => u.w = mw,
        Base::HangingFoliage => {
            if no_w {
                u.w = mw * 0.8;
            }
            u.hang = (mh - u.h).max(0.0);
        }
        _ => {}
    }
    if u.base == Base::Beam {
        u.hang = 0.0;
    }
}
