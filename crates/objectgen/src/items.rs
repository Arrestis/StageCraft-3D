// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! From tokens to items: sizes with their labels ("2m wide", "height of 3m"), phrases and
//! known words.

use crate::lex::{lex, plain_len, Tok};
use crate::recipe::{Base, Face, RoofKind};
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
        matches!(self, It::Kw(K::Base(..) | K::Open(_) | K::Roof | K::Walls | K::Drape, _))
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
        let hit = PHRASES.iter().find(|(from, _)| {
            from.iter().enumerate().all(|(k, w)| match raw.get(i + k) {
                Some(Tok::Word(x)) => x == w,
                // "two sides": the lexer turned the number word into a number.
                Some(Tok::Num(n)) => (*w == "two" && *n == 2.0) || (*w == "four" && *n == 4.0),
                _ => false,
            })
        });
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
                if matches!(self.word(k), "floor" | "ground") {
                    return Some((Dim::Sill, k + 1));
                }
            }
        }
        None
    }
}

/// Read a description into items. `unit` = metres per unit for sizes written without one.
pub fn items(text: &str, unit: f32) -> Vec<It> {
    let t = Toks(phrases(lex(text, unit)));
    let mut v: Vec<It> = Vec::new();
    let mut i = 0;
    while i < t.0.len() {
        match &t.0[i] {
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
        while matches!(t.word(k), "of" | "is" | "to" | "about") {
            k += 1;
        }
        if let Some(m) = t.size(k, unit) {
            if t.label_after(k + 1).is_none() {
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
    match lookup(w) {
        // "to the stage" is a place, not a platform.
        Some(K::Base(Base::Platform, "Stage")) if i > 0 && matches!(t.word(i - 1), "the" | "on" | "of" | "to" | "my") => v.push(It::Kw(K::Fill, w.into())),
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
