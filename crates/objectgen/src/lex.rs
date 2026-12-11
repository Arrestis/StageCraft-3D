// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Words, numbers and lengths. "1m x 2m", "6ft x 8ft", "6'6\"", "1200mm", "two metres",
//! "1 1/2 ft" and "1x2m" all become lengths in metres.

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// A length in metres, and the unit it was written in (metres per unit).
    Len(f32, f32),
    /// A number with no unit.
    Num(f32),
    /// An angle in degrees.
    Deg(f32),
    /// The "x" or "by" between two sizes.
    By,
    Word(String),
    /// A comma, full stop, bracket…
    Stop,
}

const FT: f32 = 0.3048;
const INCH: f32 = 0.0254;

/// Metres in a unit of length.
pub fn unit_of(w: &str) -> Option<f32> {
    Some(match w {
        "m" | "metre" | "metres" | "meter" | "meters" => 1.0,
        "cm" | "centimetre" | "centimetres" | "centimeter" | "centimeters" => 0.01,
        "mm" | "millimetre" | "millimetres" | "millimeter" | "millimeters" | "mil" => 0.001,
        "ft" | "foot" | "feet" => FT,
        "in" | "inch" | "inches" => INCH,
        _ => return None,
    })
}

/// "in" is also an ordinary word: "2 in the front" is not two inches.
const NOT_INCHES: [&str; 18] = ["the", "a", "an", "front", "back", "left", "right", "centre", "center", "middle", "total", "all", "each", "my", "its", "height", "width", "diameter"];

fn number_word(w: &str) -> Option<f32> {
    Some(match w {
        "one" | "single" => 1.0,
        "two" | "pair" | "couple" | "twin" => 2.0,
        "three" => 3.0,
        "four" => 4.0,
        "five" => 5.0,
        "six" => 6.0,
        "seven" => 7.0,
        "eight" => 8.0,
        "nine" => 9.0,
        "ten" => 10.0,
        "eleven" => 11.0,
        "twelve" => 12.0,
        _ => return None,
    })
}

/// Every length in some words, in metres, in order ("2m x 5ft", "1 x 2 x 2"). `unit` = metres
/// per unit for numbers with none, which only count next to an "x".
pub fn lengths(text: &str, unit: f32) -> Vec<f32> {
    let t = lex(text, unit);
    let by = |i: usize| t.get(i) == Some(&Tok::By);
    t.iter()
        .enumerate()
        .filter_map(|(i, k)| match k {
            Tok::Len(m, _) => Some(*m),
            Tok::Num(n) if by(i + 1) || (i > 0 && by(i - 1)) => Some(plain_len(*n, unit)),
            _ => None,
        })
        .collect()
}

struct Scan {
    c: Vec<char>,
    i: usize,
}

impl Scan {
    fn at(&self, k: usize) -> char {
        self.c.get(k).copied().unwrap_or(' ')
    }
    fn skip_spaces(&self, mut k: usize) -> usize {
        while k < self.c.len() && self.c[k] == ' ' {
            k += 1;
        }
        k
    }
    fn word_at(&self, k: usize) -> String {
        self.c[k.min(self.c.len())..].iter().take_while(|c| c.is_alphabetic()).collect()
    }
    fn number_starts(&self, k: usize) -> bool {
        self.at(k).is_ascii_digit() || (self.at(k) == '.' && self.at(k + 1).is_ascii_digit()) || matches!(self.at(k), '½' | '¼' | '¾')
    }
    /// A plain number at `k`: its value and where it ends. Reads 2, 2.5, 1,200, 1/2 and 1 1/2.
    fn number(&self, mut k: usize) -> Option<(f32, usize)> {
        let part = |c: char| match c {
            '½' => Some(0.5),
            '¼' => Some(0.25),
            '¾' => Some(0.75),
            _ => None,
        };
        if let Some(f) = part(self.at(k)) {
            return Some((f, k + 1));
        }
        if !self.number_starts(k) {
            return None;
        }
        let mut s = String::new();
        loop {
            let c = self.at(k);
            if c.is_ascii_digit() {
                s.push(c);
            } else if c == '.' && !s.contains('.') && self.at(k + 1).is_ascii_digit() {
                s.push(c);
            } else if c == ',' && (1..=3).all(|j| self.at(k + j).is_ascii_digit()) && !self.at(k + 4).is_ascii_digit() {
                // thousands: 1,200
            } else {
                break;
            }
            k += 1;
        }
        let mut v: f32 = s.parse().ok()?;
        if let Some(f) = part(self.at(k)) {
            return Some((v + f, k + 1));
        }
        let digits = |mut j: usize| -> Option<(f32, usize)> {
            let from = j;
            while self.at(j).is_ascii_digit() {
                j += 1;
            }
            let t: String = self.c[from.min(self.c.len())..j.min(self.c.len())].iter().collect();
            t.parse().ok().map(|n| (n, j))
        };
        if self.at(k) == '/' {
            if let Some((den, e)) = digits(k + 1).filter(|x| x.0 > 0.0) {
                return Some((v / den, e));
            }
        }
        // "1 1/2"
        if self.at(k) == ' ' {
            if let Some((num, e)) = digits(k + 1) {
                if self.at(e) == '/' {
                    if let Some((den, e2)) = digits(e + 1).filter(|x| x.0 > 0.0) {
                        v += num / den;
                        k = e2;
                    }
                }
            }
        }
        Some((v, k))
    }
    /// The unit after a number ending at `k`: metres per unit, and where it ends.
    fn unit(&self, k: usize) -> Option<(f32, usize)> {
        let j = self.skip_spaces(k);
        let j = if self.at(j) == '-' && self.at(j + 1).is_alphabetic() { j + 1 } else { j };
        match self.at(j) {
            '\'' if self.at(j + 1) == '\'' => return Some((INCH, j + 2)),
            '\'' => return Some((FT, j + 1)),
            '"' => return Some((INCH, j + 1)),
            _ => {}
        }
        let w = self.word_at(j);
        let end = j + w.chars().count();
        if let Some(u) = unit_of(&w) {
            if w == "in" && j > k {
                let next = self.word_at(self.skip_spaces(end));
                if NOT_INCHES.contains(&next.as_str()) {
                    return None;
                }
            }
            return Some((u, end));
        }
        // "1mx2m"
        if let Some(u) = w.strip_suffix('x').and_then(unit_of) {
            if self.number_starts(self.skip_spaces(end)) {
                return Some((u, end - 1));
            }
        }
        None
    }
}

/// A number written without a unit: the person's usual unit, or millimetres if it is large.
pub fn plain_len(n: f32, unit: f32) -> f32 {
    if n >= 100.0 {
        n * 0.001
    } else {
        n * unit
    }
}

/// Split a description into tokens. `unit` = metres per unit for sizes written without one.
pub fn lex(text: &str, unit: f32) -> Vec<Tok> {
    let clean: String = text
        .to_lowercase()
        .chars()
        .map(|c| match c {
            '×' | '✕' | '*' => 'x',
            '’' | '‘' | '′' => '\'',
            '”' | '“' | '″' => '"',
            '\n' | '\t' | '\r' | '\u{a0}' => ' ',
            '–' | '—' => '-',
            c => c,
        })
        .collect();
    let mut s = Scan { c: clean.chars().collect(), i: 0 };
    let mut out: Vec<Tok> = Vec::new();
    while s.i < s.c.len() {
        let c = s.at(s.i);
        if let Some((v, end)) = s.number(s.i) {
            let j = s.skip_spaces(end);
            let w = s.word_at(j);
            if s.at(j) == '°' || w == "deg" || w == "degree" || w == "degrees" {
                out.push(Tok::Deg(v));
                s.i = if s.at(j) == '°' { j + 1 } else { j + w.chars().count() };
                continue;
            }
            match s.unit(end) {
                Some((u, e)) => {
                    let mut m = v * u;
                    s.i = e;
                    // 5'6", 5 ft 6 in
                    if u == FT {
                        let k = s.skip_spaces(e);
                        if let Some((n, e2)) = s.number(k) {
                            match s.unit(e2) {
                                Some((u2, e3)) if u2 == INCH => {
                                    m += n * INCH;
                                    s.i = e3;
                                }
                                None if s.at(e - 1) == '\'' && k == e => {
                                    m += n * INCH;
                                    s.i = e2;
                                }
                                _ => {}
                            }
                        }
                    }
                    out.push(Tok::Len(m, u));
                }
                None => {
                    out.push(Tok::Num(v));
                    s.i = end;
                }
            }
        } else if c.is_alphabetic() {
            let w = s.word_at(s.i);
            // "2x3": the x ends where the digits start again.
            s.i += w.chars().count();
            match w.as_str() {
                "x" | "by" => out.push(Tok::By),
                _ => out.push(Tok::Word(w)),
            }
        } else {
            match c {
                '&' | '+' => out.push(Tok::Word("and".into())),
                ',' | ';' | '.' | '(' | ')' | '!' | '?' => out.push(Tok::Stop),
                _ => {}
            }
            s.i += 1;
        }
    }
    join_units(out, unit)
}

/// Number words ("two metres", "half a metre") and units shared along a chain ("1 x 2m").
fn join_units(t: Vec<Tok>, unit: f32) -> Vec<Tok> {
    let mut v: Vec<Tok> = Vec::new();
    let mut i = 0;
    let word = |t: &[Tok], i: usize| -> String {
        match t.get(i) {
            Some(Tok::Word(w)) => w.clone(),
            _ => String::new(),
        }
    };
    while i < t.len() {
        if let Tok::Word(w) = &t[i] {
            if w == "half" {
                let k = if word(&t, i + 1) == "a" { i + 2 } else { i + 1 };
                if let Some(u) = unit_of(&word(&t, k)) {
                    v.push(Tok::Len(0.5 * u, u));
                    i = k + 1;
                    continue;
                }
            }
            if let Some(n) = number_word(w) {
                if let Some(u) = unit_of(&word(&t, i + 1)).filter(|_| word(&t, i + 1) != "in") {
                    v.push(Tok::Len(n * u, u));
                    i += 2;
                } else {
                    v.push(Tok::Num(n));
                    i += 1;
                    if word(&t, i) == "of" {
                        i += 1;
                    }
                }
                continue;
            }
        }
        v.push(t[i].clone());
        i += 1;
    }
    // Chains: every size either side of an x. Numbers borrow the unit of the sizes near them.
    let mut i = 0;
    while i < v.len() {
        let mut idx = vec![i];
        let mut k = i;
        if matches!(v[i], Tok::Len(..) | Tok::Num(_)) {
            while k + 2 < v.len() && v[k + 1] == Tok::By && matches!(v[k + 2], Tok::Len(..) | Tok::Num(_)) {
                k += 2;
                idx.push(k);
            }
        }
        if idx.len() > 1 {
            let of = |j: usize| if let Tok::Len(_, u) = v[j] { Some(u) } else { None };
            let units: Vec<Option<f32>> = idx.iter().map(|j| of(*j)).collect();
            for (n, j) in idx.iter().enumerate() {
                if let Tok::Num(x) = v[*j] {
                    let near = units[n..].iter().flatten().next().or_else(|| units[..n].iter().rev().flatten().next()).copied();
                    v[*j] = match near {
                        Some(u) => Tok::Len(x * u, u),
                        None => Tok::Len(plain_len(x, unit), unit),
                    };
                }
            }
        }
        i = k + 1;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lens(s: &str) -> Vec<f32> {
        lex(s, 1.0).into_iter().filter_map(|t| if let Tok::Len(m, _) = t { Some((m * 1000.0).round() / 1000.0) } else { None }).collect()
    }

    #[test]
    fn sizes_in_every_unit() {
        assert_eq!(lens("1m x 2m"), vec![1.0, 2.0]);
        assert_eq!(lens("1mx2m"), vec![1.0, 2.0]);
        assert_eq!(lens("1 x 2m"), vec![1.0, 2.0]);
        assert_eq!(lens("1m by 2"), vec![1.0, 2.0]);
        assert_eq!(lens("120cm x 2400 mm"), vec![1.2, 2.4]);
        assert_eq!(lens("1200 x 2400"), vec![1.2, 2.4], "big plain numbers are millimetres");
        assert_eq!(lens("2 x 3 x 4"), vec![2.0, 3.0, 4.0]);
        assert_eq!(lens("6 x 8 ft"), vec![1.829, 2.438]);
        assert_eq!(lens("6'6\" tall"), vec![1.981]);
        assert_eq!(lens("5 ft 6 in"), vec![1.676]);
        assert_eq!(lens("1 1/2 ft"), vec![0.457]);
        assert_eq!(lens("two metres"), vec![2.0]);
        assert_eq!(lens("half a metre"), vec![0.5]);
        assert_eq!(lens("1.2-metre"), vec![1.2]);
        assert_eq!(lens("6in thick"), vec![0.152]);
        assert!(lens("2 in the front").is_empty(), "that isn't two inches");
        assert_eq!(lex("45 degrees", 1.0), vec![Tok::Deg(45.0)]);
        assert_eq!(lex("4 x 8", FT).len(), 3);
        assert!(matches!(lex("4 x 8", FT)[0], Tok::Len(m, _) if (m - 1.2192).abs() < 1e-4), "feet when the person works in feet");
    }
}
