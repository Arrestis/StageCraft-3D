// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Open Sound Control 1.0 messages: encoding, decoding (including bundles) and reading
//! arguments typed as text ("1 2.5 hello \"two words\"").

#[derive(Clone, Debug, PartialEq)]
pub enum OscArg {
    Int(i32),
    Float(f32),
    Str(String),
}

impl OscArg {
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            OscArg::Int(i) => Some(*i as f32),
            OscArg::Float(f) => Some(*f),
            OscArg::Str(s) => s.parse().ok(),
        }
    }
    pub fn text(&self) -> String {
        match self {
            OscArg::Int(i) => i.to_string(),
            OscArg::Float(f) => format!("{f}"),
            OscArg::Str(s) => format!("\"{s}\""),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OscMsg {
    pub addr: String,
    pub args: Vec<OscArg>,
}

impl OscMsg {
    pub fn new(addr: &str, args: Vec<OscArg>) -> Self {
        OscMsg { addr: addr.to_string(), args }
    }
    /// One line for the message monitor.
    pub fn text(&self) -> String {
        let a: Vec<String> = self.args.iter().map(|a| a.text()).collect();
        if a.is_empty() {
            self.addr.clone()
        } else {
            format!("{} {}", self.addr, a.join(" "))
        }
    }
}

fn pad_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.push(0);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

pub fn encode(m: &OscMsg) -> Vec<u8> {
    let mut out = Vec::new();
    pad_str(&mut out, &m.addr);
    let mut tags = String::from(",");
    for a in &m.args {
        tags.push(match a {
            OscArg::Int(_) => 'i',
            OscArg::Float(_) => 'f',
            OscArg::Str(_) => 's',
        });
    }
    pad_str(&mut out, &tags);
    for a in &m.args {
        match a {
            OscArg::Int(i) => out.extend_from_slice(&i.to_be_bytes()),
            OscArg::Float(f) => out.extend_from_slice(&f.to_be_bytes()),
            OscArg::Str(s) => pad_str(&mut out, s),
        }
    }
    out
}

fn read_str(b: &[u8], pos: &mut usize) -> Option<String> {
    let start = *pos;
    let end = start + b.get(start..)?.iter().position(|c| *c == 0)?;
    let s = String::from_utf8_lossy(&b[start..end]).to_string();
    *pos = (end + 4) & !3;
    Some(s)
}

fn read_u32(b: &[u8], pos: &mut usize) -> Option<u32> {
    let v = u32::from_be_bytes(b.get(*pos..*pos + 4)?.try_into().ok()?);
    *pos += 4;
    Some(v)
}

fn decode_one(b: &[u8], out: &mut Vec<OscMsg>, depth: u32) -> Option<()> {
    if depth > 4 {
        return None;
    }
    if b.starts_with(b"#bundle\0") {
        let mut pos = 16;
        while pos + 4 <= b.len() {
            let n = read_u32(b, &mut pos)? as usize;
            let part = b.get(pos..pos + n)?;
            decode_one(part, out, depth + 1);
            pos += n;
        }
        return Some(());
    }
    let mut pos = 0;
    let addr = read_str(b, &mut pos)?;
    if !addr.starts_with('/') {
        return None;
    }
    let mut args = Vec::new();
    if pos < b.len() {
        let tags = read_str(b, &mut pos)?;
        for t in tags.chars().skip(1) {
            match t {
                'i' => args.push(OscArg::Int(read_u32(b, &mut pos)? as i32)),
                'f' => args.push(OscArg::Float(f32::from_bits(read_u32(b, &mut pos)?))),
                's' | 'S' => args.push(OscArg::Str(read_str(b, &mut pos)?)),
                'h' | 't' | 'd' => {
                    let hi = read_u32(b, &mut pos)? as u64;
                    let lo = read_u32(b, &mut pos)? as u64;
                    let v = (hi << 32) | lo;
                    args.push(if t == 'd' { OscArg::Float(f64::from_bits(v) as f32) } else { OscArg::Int(v as i32) });
                }
                'T' => args.push(OscArg::Int(1)),
                'F' | 'N' | 'I' => args.push(OscArg::Int(0)),
                'b' => {
                    let n = read_u32(b, &mut pos)? as usize;
                    pos = (pos + n + 3) & !3;
                }
                _ => break,
            }
        }
    }
    out.push(OscMsg { addr, args });
    Some(())
}

/// Every message in a packet (a bundle can hold several).
pub fn decode(b: &[u8]) -> Vec<OscMsg> {
    let mut out = Vec::new();
    decode_one(b, &mut out, 0);
    out
}

/// Arguments typed as text: whole numbers become ints, numbers with a point floats, the rest
/// strings ("quotes" keep spaces together).
pub fn parse_args(text: &str) -> Vec<OscArg> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut was_quoted = false;
    let flush = |cur: &mut String, was_quoted: &mut bool, out: &mut Vec<OscArg>| {
        if cur.is_empty() && !*was_quoted {
            return;
        }
        let s = std::mem::take(cur);
        if *was_quoted {
            out.push(OscArg::Str(s));
        } else if let Ok(i) = s.parse::<i32>() {
            out.push(OscArg::Int(i));
        } else if let Ok(f) = s.parse::<f32>() {
            out.push(OscArg::Float(f));
        } else {
            out.push(OscArg::Str(s));
        }
        *was_quoted = false;
    };
    for c in text.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                was_quoted = true;
            }
            c if c.is_whitespace() && !quoted => flush(&mut cur, &mut was_quoted, &mut out),
            c => cur.push(c),
        }
    }
    flush(&mut cur, &mut was_quoted, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_every_type() {
        let m = OscMsg::new("/eos/cue/1/2.5/fire", vec![OscArg::Int(7), OscArg::Float(0.5), OscArg::Str("hello".into())]);
        let b = encode(&m);
        assert_eq!(b.len() % 4, 0);
        assert_eq!(decode(&b), vec![m]);
    }

    #[test]
    fn known_bytes_for_a_qlab_go() {
        assert_eq!(encode(&OscMsg::new("/go", vec![])), b"/go\0,\0\0\0".to_vec());
    }

    #[test]
    fn bundles_hold_several_messages() {
        let a = encode(&OscMsg::new("/a", vec![OscArg::Int(1)]));
        let b = encode(&OscMsg::new("/b", vec![]));
        let mut p = b"#bundle\0".to_vec();
        p.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
        for m in [&a, &b] {
            p.extend_from_slice(&(m.len() as u32).to_be_bytes());
            p.extend_from_slice(m);
        }
        let d = decode(&p);
        assert_eq!(d.len(), 2);
        assert_eq!(d[1].addr, "/b");
    }

    #[test]
    fn typed_text_arguments() {
        assert_eq!(parse_args("1 2.5 go \"two words\""), vec![OscArg::Int(1), OscArg::Float(2.5), OscArg::Str("go".into()), OscArg::Str("two words".into())]);
        assert!(parse_args("   ").is_empty());
    }

    #[test]
    fn junk_is_ignored() {
        assert!(decode(b"hello").is_empty());
        assert!(decode(&[]).is_empty());
    }
}
