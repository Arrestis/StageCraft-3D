// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From tokens to items: sizes with their labels ("2m wide", "height of 3m"), phrases and
//! known words.

use crate::lex::{lex, plain_len, Tok};
use crate::lexicon::{find, longest, TERMS};
use crate::recipe::{Face, RoofKind};
use crate::vocab::{lookup, Dim, Flag, K, PHRASES};

#[derive(Clone, Debug, PartialEq)]
pub enum It {
    /// Sizes with no label: "1m x 2m".
    Sizes(Vec<f32>),
    Dim(Dim, f32),
    Num(f32),
    Deg(f32),
    /// "left of the front": to one side of a face.
    FaceX(Face, f32),
    Kw(K, String),
    Unknown(String),
}

impl It {
    /// Something that starts a new thing (box, door, roof…).
    pub fn is_noun(&self) -> bool {
        matches!(self, It::Kw(K::Thing(_) | K::Open(_) | K::Roof | K::Walls | K::Shutters, _))
    }
    pub fn is_break(&self) -> bool {
        matches!(self, It::Kw(K::Break, _))
    }
}

/// Swap phrases for the single words they mean.
fn phrases(raw: Vec<Tok>) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        // The longest one that fits here.
        let hit = PHRASES.iter().filter(|(from, _)| {
            from.iter().enumerate().all(|(k, w)| match raw.get(i + k) {
                Some(Tok::Word(x)) => x == w,
                // "two sides": the lexer turned the number word into a number.
                Some(Tok::Num(n)) => (*w == "two" && *n == 2.0) || (*w == "four" && *n == 4.0),
                _ => false,
            })
        }).max_by_key(|(from, _)| from.len());
        match hit {
            Some((from, to)) => {
                out.extend(to.split(' ').map(|w| Tok::Word(w.to_string())));
                i += from.len();
            }
            None => {
                out.push(raw[i].clone());
                i += 1;
            }
        }
    }
    out
}

struct Toks(Vec<Tok>);

impl Toks {
    fn word(&self, i: usize) -> &str {
        match self.0.get(i) {
            Some(Tok::Word(w)) => w.as_str(),
            _ => "",
        }
    }
    fn dim(&self, i: usize) -> Option<Dim> {
        match lookup(self.word(i)) {
            Some(K::Dim(d)) => Some(d),
            Some(K::Flag(Flag::Bevel)) => Some(Dim::Bevel),
            _ => None,
        }
    }
    fn is_by(&self, i: usize) -> bool {
        self.0.get(i) == Some(&Tok::By)
    }
    fn is_size(&self, i: usize) -> bool {
        matches!(self.0.get(i), Some(Tok::Len(..) | Tok::Num(_)))
    }
    /// The size at `i`, in metres.
    fn size(&self, i: usize, unit: f32) -> Option<f32> {
        match self.0.get(i) {
            Some(Tok::Len(m, _)) => Some(*m),
            Some(Tok::Num(n)) => Some(plain_len(*n, unit)),
            _ => None,
        }
    }
    /// A label after a size: "2m wide", "2m in height", "90cm off the floor". Returns the label
    /// and where it ends.
    fn label_after(&self, i: usize) -> Option<(Dim, usize)> {
        if let Some(d) = self.dim(i) {
            return Some((d, i + 1));
        }
        if self.word(i) == "in" {
            if let Some(d) = self.dim(i + 1) {
                return Some((d, i + 2));
            }
        }
        if matches!(self.word(i), "off" | "above" | "from" | "up") {
            for k in i + 1..i + 5 {
                if matches!(self.word(k), "floor" | "ground" | "stage" | "deck") {
                    return Some((Dim::Sill, k + 1));
                }
            }
        }
        None
    }
    /// The thing named from `i` on: its number in the lexicon, and where its name ends.
    fn thing(&self, i: usize) -> Option<(usize, usize)> {
        let words: Vec<&str> = (0..4)
            .map(|k| match self.0.get(i + k) {
                // "two-fold": the lexer read a number.
                Some(Tok::Num(n)) if *n == 2.0 => "two",
                _ => self.word(i + k),
            })
            .take_while(|w| !w.is_empty())
            .collect();
        longest(&words).map(|(t, n)| (t, i + n))
    }
}

/// Read a description into items. `unit` = metres per unit for sizes written without one.
pub fn items(text: &str, unit: f32) -> Vec<It> {
    let t = Toks(phrases(lex(text, unit)));
    let mut v: Vec<It> = Vec::new();
    let mut i = 0;
    while i < t.0.len() {
        match &t.0[i] {
            Tok::Num(n) if *n == 2.0 && t.word(i + 1).starts_with("fold") => {
                if let Some((x, k)) = t.thing(i) {
                    v.push(It::Kw(K::Thing(x), "fold".into()));
                    i = k;
                } else {
                    i += 1;
                }
            }
            Tok::Len(..) | Tok::Num(_) => i = sizes(&t, i, unit, &mut v),
            Tok::Deg(d) => {
                v.push(It::Deg(*d));
                i += 1;
            }
            Tok::By => i += 1,
            Tok::Stop => {
                v.push(It::Kw(K::Break, ",".into()));
                i += 1;
            }
            Tok::Word(w) => i = word(&t, i, &w.clone(), unit, &mut v),
        }
    }
    v
}

/// A size, or a run of them joined by "x". Returns where it ends.
fn sizes(t: &Toks, mut i: usize, unit: f32, v: &mut Vec<It>) -> usize {
    let mut plain = Vec::new();
    let chained = t.is_by(i + 1) && t.is_size(i + 2);
    loop {
        let is_len = matches!(t.0[i], Tok::Len(..));
        let num = if let Tok::Num(n) = t.0[i] { n } else { 0.0 };
        let Some(m) = t.size(i, unit) else { break };
        i += 1;
        match t.label_after(i) {
            Some((d, k)) => {
                v.push(It::Dim(d, m));
                i = k;
            }
            None if is_len || chained => plain.push(m),
            None => v.push(It::Num(num)),
        }
        if t.is_by(i) && t.is_size(i + 1) {
            i += 1;
        } else {
            break;
        }
    }
    if !plain.is_empty() {
        v.push(It::Sizes(plain));
    }
    i
}

/// One word (and any it belongs with). Returns where it ends.
fn word(t: &Toks, i: usize, w: &str, unit: f32, v: &mut Vec<It>) -> usize {
    // "wall height 2.2m", "base height…": the wall is only being measured.
    if matches!(w, "wall" | "walls" | "base") && t.dim(i + 1).is_some() {
        return i + 1;
    }
    // A label before a size: "width 2m", "height of 3m".
    if let Some(d) = t.dim(i) {
        let mut k = i + 1;
        while matches!(t.word(k), "of" | "is" | "to" | "about" | "at" | "angle" | "through" | "height" | "up") {
            k += 1;
        }
        if d == Dim::Arc {
            // "a 90 degree arc", "an arc of 90 degrees", "curve 90".
            match (t.0.get(k), v.last()) {
                (Some(Tok::Deg(x) | Tok::Num(x)), _) => {
                    v.push(It::Dim(Dim::Arc, *x));
                    return k + 1;
                }
                (_, Some(It::Deg(x))) if t.thing(i).is_none() => {
                    let x = *x;
                    v.pop();
                    v.push(It::Dim(Dim::Arc, x));
                    return i + 1;
                }
                _ => {}
            }
        } else if let Some(m) = t.size(k, unit) {
            // Step sizes are said label first: "riser height 0.18m tread depth 0.28m".
            if t.label_after(k + 1).is_none() || matches!(d, Dim::Riser | Dim::Tread) {
                v.push(It::Dim(d, m));
                return k + 1;
            }
        }
    }
    // "pulled up to 2m", "extruded by 2m"
    if matches!(w, "pull" | "pulled" | "extrude" | "extruded" | "push" | "pushed" | "raised" | "rising") {
        let mut k = i + 1;
        while matches!(t.word(k), "up" | "out" | "to") || t.is_by(k) {
            k += 1;
        }
        if let Some(m) = t.size(k, unit) {
            v.push(It::Dim(Dim::H, m));
            return k + 1;
        }
    }
    // "flat roof" is a roof; a "flat" on its own is a piece of scenery.
    if w == "flat" && matches!(t.word(i + 1), "roof" | "top" | "roofed" | "lid" | "cap") {
        v.push(It::Kw(K::RoofAdj(RoofKind::Flat), w.into()));
        return i + 1;
    }
    if w == "cone" && t.word(i + 1) == "roof" {
        v.push(It::Kw(K::RoofAdj(RoofKind::Cone), w.into()));
        return i + 1;
    }
    // "curved through 120 degrees"
    if w == "curved" {
        let mut k = i + 1;
        while matches!(t.word(k), "round" | "around" | "through" | "to" | "at" | "by" | "in") {
            k += 1;
        }
        if let Some(Tok::Deg(x)) = t.0.get(k) {
            v.push(It::Kw(K::Flag(Flag::Curved), w.into()));
            v.push(It::Dim(Dim::Arc, *x));
            return k + 1;
        }
    }
    // "a wide leafy canopy"
    if matches!(w, "wide" | "broad" | "big" | "large" | "full" | "spreading" | "leafy") {
        if let Some(k) = (i + 1..i + 4).find(|k| matches!(t.word(*k), "canopy" | "crown" | "top") && (i + 1..*k).all(|j| matches!(t.word(j), "leafy" | "green" | "spreading" | "dense" | "lush" | "wide" | "full"))) {
            if w != "leafy" {
                v.push(It::Kw(K::Flag(Flag::WideTop), w.into()));
            }
            if (i..k).any(|j| matches!(t.word(j), "dense" | "lush" | "full")) {
                v.push(It::Kw(K::Flag(Flag::Dense), w.into()));
            }
            return k + 1;
        }
    }
    for (x, deg) in [("semicircle", 180.0), ("semicircular", 180.0), ("quartercircle", 90.0), ("fullcircle", 360.0)] {
        if w == x {
            v.push(It::Kw(K::Flag(Flag::Curved), w.into()));
            v.push(It::Dim(Dim::Arc, deg));
            return i + 1;
        }
    }
    // "brick walls" are the walls of whatever is being built.
    if let Some((x, k)) = t.thing(i).filter(|_| w != "walls") {
        let term = &TERMS[x];
        let before = if i > 0 { t.word(i - 1) } else { "" };
        // "to the stage" is a place, not a platform.
        let place = Some(x) == find("stage") && matches!(before, "the" | "on" | "of" | "to" | "my");
        // "door trim and header": part of the doorway.
        let part = Some(x) == find("header") && matches!(v.last(), Some(It::Kw(K::Open(_) | K::Break | K::Article | K::Flag(_), _))) && v.iter().any(|y| matches!(y, It::Kw(K::Open(_), _)));
        // "four legs" of a table aren't curtains.
        let legs = term.words[0] == "leg" && v.iter().any(|y| matches!(y, It::Kw(K::Thing(z), _) if matches!(TERMS[*z].cat, crate::lexicon::Cat::Furniture | crate::lexicon::Cat::Platforms)));
        if legs && matches!(v.last(), Some(It::Num(_))) {
            v.pop();
        }
        v.push(It::Kw(if place || part || legs { K::Fill } else { K::Thing(x) }, w.into()));
        return k;
    }
    match lookup(w) {
        Some(K::Face(f)) => {
            // "front left", "left of the front", "right side of the back".
            let sign = |f: Face| match f {
                Face::Left => Some(-1.0),
                Face::Right => Some(1.0),
                _ => None,
            };
            let mut k = i + 1;
            while matches!(t.word(k), "side" | "hand" | "of" | "the") {
                k += 1;
            }
            let next = match lookup(t.word(k)) {
                Some(K::Face(g)) => Some(g),
                _ => None,
            };
            let joined = match (f, next) {
                (Face::Front | Face::Back, Some(g)) if k == i + 1 => sign(g).map(|s| (f, s)),
                (_, Some(g @ (Face::Front | Face::Back))) => sign(f).map(|s| (g, s)),
                _ => None,
            };
            if let Some((g, s)) = joined {
                v.push(It::FaceX(g, s));
                return k + 1;
            }
            v.push(It::Kw(K::Face(f), w.into()));
        }
        Some(k) => v.push(It::Kw(k, w.into())),
        None => v.push(It::Unknown(w.into())),
    }
    i + 1
}
