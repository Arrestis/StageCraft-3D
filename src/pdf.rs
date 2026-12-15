// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! A small PDF writer for drawings: lines, boxes, text in the built-in Helvetica fonts and
//! JPEG pictures. No compression, no outside libraries.

/// Helvetica glyph widths (1/1000 em) for characters 32..=126.
const HELV: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833,
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334,
    260, 334, 584,
];
const HELV_B: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833,
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389,
    280, 389, 584,
];

#[derive(Clone, Copy, PartialEq)]
pub enum Font {
    Regular,
    Bold,
}

/// A character in WinAnsi (the built-in fonts' encoding); anything else prints as "?".
fn ansi(c: char) -> u8 {
    match c {
        '–' => 0x96,
        '—' => 0x97,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '…' => 0x85,
        '→' | '›' => 0x9B,
        '−' => b'-',
        c if (c as u32) < 0x100 && (c as u32) >= 0x20 => c as u32 as u8,
        _ => b'?',
    }
}

/// Drops icons and emoji the built-in fonts don't have.
pub fn printable(s: &str) -> String {
    let t: String = s.chars().filter(|&c| ansi(c) != b'?' || c == '?').collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn width(s: &str, f: Font, size: f32) -> f32 {
    let t = if f == Font::Bold { &HELV_B } else { &HELV };
    s.chars()
        .map(|c| {
            let b = ansi(c);
            if (32..=126).contains(&b) {
                t[(b - 32) as usize] as f32
            } else {
                556.0
            }
        })
        .sum::<f32>()
        * size
        / 1000.0
}

fn esc(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for c in s.chars() {
        let b = ansi(c);
        if b == b'(' || b == b')' || b == b'\\' {
            out.push(b'\\');
        }
        out.push(b);
    }
    out
}

pub struct Image {
    pub jpeg: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

#[derive(Default)]
pub struct Page {
    ops: Vec<u8>,
    images: Vec<usize>,
}

impl Page {
    fn op(&mut self, s: String) {
        self.ops.extend_from_slice(s.as_bytes());
        self.ops.push(b'\n');
    }
    /// Line width and grey (0 = black, 1 = white) for the lines that follow.
    pub fn pen(&mut self, w: f32, grey: f32) {
        self.op(format!("{w:.2} w {grey:.3} G"));
    }
    pub fn dash(&mut self, on: f32, off: f32) {
        if on <= 0.0 {
            self.op("[] 0 d".into());
        } else {
            self.op(format!("[{on:.1} {off:.1}] 0 d"));
        }
    }
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.op(format!("{x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S"));
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.op(format!("{x:.2} {y:.2} {w:.2} {h:.2} re S"));
    }
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: [f32; 3]) {
        self.op(format!("{:.3} {:.3} {:.3} rg {x:.2} {y:.2} {w:.2} {h:.2} re f", c[0], c[1], c[2]));
    }
    /// Text with its left end at (x, y) on the baseline.
    pub fn text(&mut self, x: f32, y: f32, s: &str, f: Font, size: f32, grey: f32) {
        let name = if f == Font::Bold { "F2" } else { "F1" };
        let mut b = format!("BT {grey:.3} g /{name} {size:.2} Tf {x:.2} {y:.2} Td (").into_bytes();
        b.extend_from_slice(&esc(&printable(s)));
        b.extend_from_slice(b") Tj ET\n");
        self.ops.extend_from_slice(&b);
    }
    pub fn text_mid(&mut self, x: f32, y: f32, s: &str, f: Font, size: f32, grey: f32) {
        let w = width(&printable(s), f, size);
        self.text(x - w * 0.5, y, s, f, size, grey);
    }
    /// Text turned a quarter turn anticlockwise (reads bottom to top), centred on (x, y).
    pub fn text_up(&mut self, x: f32, y: f32, s: &str, f: Font, size: f32, grey: f32) {
        let name = if f == Font::Bold { "F2" } else { "F1" };
        let w = width(&printable(s), f, size);
        let mut b = format!("BT {grey:.3} g /{name} {size:.2} Tf 0 1 -1 0 {x:.2} {:.2} Tm (", y - w * 0.5).into_bytes();
        b.extend_from_slice(&esc(&printable(s)));
        b.extend_from_slice(b") Tj ET\n");
        self.ops.extend_from_slice(&b);
    }
    /// Picture `k` (from `Doc::add_image`) drawn into the box (x, y, w, h).
    pub fn image(&mut self, k: usize, x: f32, y: f32, w: f32, h: f32) {
        if !self.images.contains(&k) {
            self.images.push(k);
        }
        self.op(format!("q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm /Im{k} Do Q"));
    }
}

pub struct Doc {
    pub w: f32,
    pub h: f32,
    pub title: String,
    pub pages: Vec<Page>,
    images: Vec<Image>,
}

impl Doc {
    pub fn new(w: f32, h: f32, title: &str) -> Doc {
        Doc { w, h, title: title.to_string(), pages: Vec::new(), images: Vec::new() }
    }
    pub fn add_image(&mut self, im: Image) -> usize {
        self.images.push(im);
        self.images.len() - 1
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut offsets: Vec<usize> = Vec::new();
        // Objects: 1 catalog, 2 pages, 3-4 fonts, 5 info, then images, then page + content pairs.
        let first_page = 6 + self.images.len();
        let obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
            offsets.push(pdf.len());
            pdf.extend_from_slice(format!("{} 0 obj\n", offsets.len()).as_bytes());
            pdf.extend_from_slice(body);
            pdf.extend_from_slice(b"\nendobj\n");
        };
        obj(&mut pdf, &mut offsets, b"<< /Type /Catalog /Pages 2 0 R >>");
        let kids: Vec<String> = (0..self.pages.len()).map(|i| format!("{} 0 R", first_page + 2 * i)).collect();
        obj(&mut pdf, &mut offsets, format!("<< /Type /Pages /Count {} /Kids [{}] >>", self.pages.len(), kids.join(" ")).as_bytes());
        for f in ["Helvetica", "Helvetica-Bold"] {
            obj(&mut pdf, &mut offsets, format!("<< /Type /Font /Subtype /Type1 /BaseFont /{f} /Encoding /WinAnsiEncoding >>").as_bytes());
        }
        let mut info = b"<< /Title (".to_vec();
        info.extend_from_slice(&esc(&printable(&self.title)));
        info.extend_from_slice(b") /Creator (Stagecraft 3D) >>");
        obj(&mut pdf, &mut offsets, &info);
        for im in &self.images {
            let mut body = format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", im.w, im.h, im.jpeg.len()).into_bytes();
            body.extend_from_slice(&im.jpeg);
            body.extend_from_slice(b"\nendstream");
            obj(&mut pdf, &mut offsets, &body);
        }
        for (i, p) in self.pages.iter().enumerate() {
            let xo: String = p.images.iter().map(|k| format!("/Im{k} {} 0 R ", 6 + k)).collect();
            obj(
                &mut pdf,
                &mut offsets,
                format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> /XObject << {xo}>> >> /Contents {} 0 R >>", self.w, self.h, first_page + 2 * i + 1).as_bytes(),
            );
            let mut body = format!("<< /Length {} >>\nstream\n", p.ops.len()).into_bytes();
            body.extend_from_slice(&p.ops);
            body.extend_from_slice(b"\nendstream");
            obj(&mut pdf, &mut offsets, &body);
        }
        let xref = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
        for o in &offsets {
            pdf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
        }
        pdf.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).as_bytes());
        pdf
    }
}

/// Today's date as "15 Dec 2026" (UTC; good enough for a drawing's date box).
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{d} {} {y}", MONTHS[(m - 1) as usize])
}
