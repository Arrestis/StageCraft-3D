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
    let mut recipe = Recipe { prompt: text.trim().to_string(), name: String::new(), units: assemble(&draft, &mut notes) };
    notes.extend(recipe.fit());
    // Several openings on one wall share it out.
    if draft.units.iter().flat_map(|u| &u.openings).all(|o| o.x.is_none()) {
        for u in recipe.units.iter_mut().filter(|u| u.base == Base::Box) {
            for f in Face::WALLS {
                u.spread_openings(f);
            }
        }
    }
    for u in recipe.units.iter_mut().filter(|u| u.base == Base::Wall && u.openings.iter().all(|o| o.x == 0.0)) {
        u.spread_openings(Face::Front);
    }
    recipe.fit();
    recipe.name = recipe.auto_name();
    Ok(Parsed { recipe, ignored, notes })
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
        match &its[i] {
            It::Unknown(w) => self.ignore(w),
            It::Sizes(s) => mods.push(Mod::Sizes(s.clone())),
            It::Dim(d, x) => mods.push(Mod::Dim(*d, *x)),
            It::Deg(x) => mods.push(Mod::Deg(*x)),
            It::FaceX(f, s) => mods.extend([Mod::Faces(vec![*f]), Mod::X(*s)]),
            It::Num(n) => self.number(i, *n, next),
            It::Kw(k, w) => match *k {
                K::Mat(_) | K::Color(_) | K::Shade(_) | K::RoofAdj(_) | K::Flag(_) => {
                    adjective = true;
                    mods.push(match *k {
                        K::Mat(m) => Mod::Mat(m),
                        K::Color(c) => Mod::Color(c),
                        K::Shade(s) => Mod::Shade(s),
                        K::RoofAdj(r) => Mod::Roof(r),
                        K::Flag(f) => Mod::Flag(f),
                        _ => return,
                    });
                }
                K::Drape if touching => {
                    // "a curtain wall": a finish.
                    adjective = true;
                    mods.push(Mod::Mat(FinishKind::Curtain));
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
                    (self.noun, self.article, self.the) = (false, false, false);
                }
                K::Article => (self.article, self.the) = (true, false),
                K::The => self.the = true,
                K::Fill | K::Treads => {}
                // A size word with no size.
                K::Dim(_) => self.ignore(w),
                K::Base(..) | K::Open(_) | K::Roof | K::Walls | K::Drape => {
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
        let steps_word = next.filter(|n| matches!(its[*n], It::Kw(K::Base(Base::Stairs, _), _)));
        let have_stairs = self.d.units.last().map(|u| u.base == Base::Stairs).unwrap_or(false);
        if k >= 1 && (treads_word || steps_word.is_some()) {
            if !have_stairs {
                // "5 steps": one flight with five treads.
                self.d.start(Base::Stairs, "Steps");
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
                    d.start(Base::Wall, "Wall");
                } else {
                    let u = d.walled();
                    d.cur = Target::Unit(u);
                }
            }
            K::Base(base, label) => {
                let known = d.units.iter().any(|u| u.base == base && u.label == label) || (base == Base::Wall && !d.units.is_empty());
                if self.the && known {
                    return false;
                }
                if base == Base::Frame && label == "Frame" && matches!(d.cur, Target::Open(..)) {
                    // "a door with a frame"
                    let t = d.cur;
                    d.apply(Mod::Flag(Flag::Frame), t);
                } else if base == Base::Arch && d.units.iter().any(|u| u.base.has_walls()) {
                    // "a wall with an arch": cut into it.
                    let u = d.walled();
                    let mut o = DOpen::new(OpeningKind::Doorway);
                    o.arched = true;
                    d.cut(u, o);
                } else {
                    d.start(base, label);
                }
            }
            K::Open(_) | K::Drape => {
                let kind = if let K::Open(o) = *k { o } else { OpeningKind::Curtain };
                if self.the && d.units.iter().any(|u| u.openings.iter().any(|o| o.kind == kind)) {
                    return false;
                }
                if *k == K::Drape && d.units.is_empty() {
                    // A curtain on its own.
                    d.start(Base::Wall, "Curtain");
                    d.units[0].look.mat = Some(FinishKind::Curtain);
                    return true;
                }
                if *k == K::Drape {
                    if let Target::Open(u, j) = d.cur {
                        // "a doorway with a curtain"
                        if d.units[u].openings[j].kind == OpeningKind::Doorway {
                            d.units[u].openings[j].kind = OpeningKind::Curtain;
                            return true;
                        }
                    }
                }
                let u = d.walled();
                d.cut(u, DOpen::new(kind));
            }
            K::Roof => {
                if d.units.is_empty() {
                    d.start(Base::Box, "Box");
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
        let leads = matches!(d.base, Base::Stairs | Base::Ramp);
        let s = &d.sizes;
        let no_height = s.get(Dim::H).is_none() && s.plain.is_empty();
        let no_depth = s.get(Dim::D).is_none() && s.get(Dim::Long).is_none();
        if leads && no_height && !matches!(units[0].base, Base::Stairs | Base::Ramp) && units[0].h <= 3.0 {
            // Steps up to something are as high as it is.
            u.h = units[0].h;
            if d.base == Base::Stairs {
                u.treads = d.treads.unwrap_or((u.h / 0.18).round().max(1.0) as u32).max(1);
                if no_depth {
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
            // Steps and ramps lead up to the front unless told otherwise.
            places.push(if leads { Place::Front } else { Place::Beside });
        }
        places.dedup();
        for p in places {
            let mut x = u.clone();
            x.place = p;
            units.push(x);
        }
    }
    units
}
