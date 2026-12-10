// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Builds the Stagecraft 3D PDF manual from `docs/manual/manual.txt` and its pictures,
//! offline and with no PDF library: a small PDF writer with the built-in Helvetica fonts.
//!
//! Run from the project folder:  `cargo run -p stagecraft-manual --release`
//! Output: `docs/Stagecraft-3D-Manual.pdf`.
//!
//! Markup in manual.txt (one item per line, blank lines between paragraphs):
//! `# Chapter` (starts a new page), `## Heading`, `- bullet`, `> tip`,
//! `![caption](images/file.png)`, `| table | row |` (the first row is the heading),
//! `@version` is replaced by the app version. Other lines are
//! joined into paragraphs.

use std::path::{Path, PathBuf};

const W: f32 = 595.0;
const H: f32 = 842.0;
const MARGIN: f32 = 56.0;
const TEXT_W: f32 = W - 2.0 * MARGIN;

/// Helvetica and Helvetica-Bold glyph widths (1/1000 em) for characters 32..=126.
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
enum Font {
    Regular,
    Bold,
    Italic,
}

impl Font {
    fn name(self) -> &'static str {
        match self {
            Font::Regular => "F1",
            Font::Bold => "F2",
            Font::Italic => "F3",
        }
    }
}

/// A character in WinAnsi (the built-in fonts' encoding).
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
        '›' => 0x9B,
        '‹' => 0x8B,
        '€' => 0x80,
        c if (c as u32) < 0x100 && (c as u32) >= 0x20 => c as u32 as u8,
        _ => b'?',
    }
}

/// Icons and emoji the PDF's built-in fonts don't have are left out (they'd print as "?").
fn printable(s: &str) -> String {
    let t: String = s
        .chars()
        .filter_map(|c| match c {
            '→' => Some('›'),
            '−' => Some('–'),
            '“' | '”' | '‘' | '’' | '–' | '—' | '•' | '…' | '›' | '‹' | '€' => Some(c),
            c if (c as u32) < 0x100 => Some(c),
            _ => None,
        })
        .collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ").replace(" ,", ",").replace(" .", ".")
}

fn width(s: &str, f: Font, size: f32) -> f32 {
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

fn wrap(text: &str, f: Font, size: f32, maxw: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let test = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if width(&test, f, size) > maxw && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = test;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

struct Image {
    jpeg: Vec<u8>,
    w: u32,
    h: u32,
}

struct Page {
    ops: Vec<u8>,
    images: Vec<usize>,
}

struct Doc {
    pages: Vec<Page>,
    images: Vec<Image>,
    y: f32,
    chapter: String,
}

impl Doc {
    fn new_page(&mut self) {
        self.pages.push(Page { ops: Vec::new(), images: Vec::new() });
        self.y = H - MARGIN;
    }
    fn page(&mut self) -> &mut Page {
        self.pages.last_mut().unwrap()
    }
    fn need(&mut self, h: f32) {
        if self.y - h < MARGIN + 20.0 {
            self.new_page();
        }
    }
    fn text(&mut self, x: f32, y: f32, s: &str, f: Font, size: f32, grey: f32) {
        let p = self.page();
        p.ops.extend_from_slice(format!("BT {grey:.2} g /{} {size} Tf {x:.1} {y:.1} Td (", f.name()).as_bytes());
        p.ops.extend_from_slice(&esc(s));
        p.ops.extend_from_slice(b") Tj ET\n");
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: [f32; 3]) {
        let p = self.page();
        p.ops.extend_from_slice(format!("{:.3} {:.3} {:.3} rg {x:.1} {y:.1} {w:.1} {h:.1} re f 0 g\n", rgb[0], rgb[1], rgb[2]).as_bytes());
    }
    fn para(&mut self, s: &str, f: Font, size: f32, indent: f32, grey: f32) {
        let lead = size * 1.38;
        for line in wrap(s, f, size, TEXT_W - indent) {
            self.need(lead);
            self.y -= lead;
            let y = self.y;
            self.text(MARGIN + indent, y, &line, f, size, grey);
        }
    }
    /// A table: the first row is the heading. Columns share the width by how much is in them.
    fn table(&mut self, rows: &[Vec<String>]) {
        let Some(n) = rows.iter().map(|r| r.len()).max().filter(|n| *n > 0) else { return };
        let size = 9.5;
        let lead = size * 1.32;
        let pad = 5.0;
        // Wide enough for the longest word group, within reason.
        let want: Vec<f32> = (0..n).map(|c| rows.iter().filter_map(|r| r.get(c)).map(|t| width(t, if c == 0 { Font::Bold } else { Font::Regular }, size)).fold(30.0, f32::max).min(if c == 0 { 130.0 } else { 260.0 }) + 2.0 * pad).collect();
        let total: f32 = want.iter().sum();
        let cols: Vec<f32> = want.iter().map(|w| w / total * TEXT_W).collect();
        self.y -= 2.0;
        for (k, r) in rows.iter().enumerate() {
            let cells: Vec<Vec<String>> = (0..n).map(|c| wrap(r.get(c).map(|s| s.as_str()).unwrap_or(""), if c == 0 || k == 0 { Font::Bold } else { Font::Regular }, size, cols[c] - 2.0 * pad)).collect();
            let h = cells.iter().map(|c| c.len().max(1)).max().unwrap_or(1) as f32 * lead + 5.0;
            // Keep the heading with the row under it.
            self.need(if k == 0 { h * 3.0 } else { h });
            let top = self.y;
            if k == 0 {
                self.rect(MARGIN, top - h, TEXT_W, h, [0.91, 0.86, 0.76]);
            } else {
                self.rect(MARGIN, top - h, TEXT_W, 0.5, [0.82, 0.82, 0.82]);
            }
            let mut x = MARGIN;
            for (c, lines) in cells.iter().enumerate() {
                for (j, l) in lines.iter().enumerate() {
                    let f = if c == 0 || k == 0 { Font::Bold } else { Font::Regular };
                    self.text(x + pad, top - 1.0 - lead * (j as f32 + 1.0), l, f, size, 0.12);
                }
                x += cols[c];
            }
            self.y = top - h;
        }
        self.y -= 8.0;
    }
    fn image(&mut self, path: &Path, caption: &str) {
        let img = match image::open(path) {
            Ok(i) => i.to_rgb8(),
            Err(e) => {
                eprintln!("  skipped picture {}: {e}", path.display());
                return;
            }
        };
        let (iw, ih) = img.dimensions();
        let mut jpeg = Vec::new();
        if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 82).encode_image(&img).is_err() {
            return;
        }
        let maxh = 330.0;
        let mut w = TEXT_W;
        let mut h = w * ih as f32 / iw as f32;
        if h > maxh {
            h = maxh;
            w = h * iw as f32 / ih as f32;
        }
        self.need(h + 34.0);
        self.y -= h + 6.0;
        let x = MARGIN + (TEXT_W - w) * 0.5;
        let idx = self.images.len();
        self.images.push(Image { jpeg, w: iw, h: ih });
        let y = self.y;
        let p = self.page();
        p.images.push(idx);
        p.ops.extend_from_slice(format!("q 0.6 G 0.5 w {x:.1} {y:.1} {w:.1} {h:.1} re S Q q {w:.1} 0 0 {h:.1} {x:.1} {y:.1} cm /Im{idx} Do Q\n").as_bytes());
        if !caption.is_empty() {
            for line in wrap(caption, Font::Italic, 9.5, TEXT_W) {
                self.y -= 13.0;
                let cw = width(&line, Font::Italic, 9.5);
                let y = self.y;
                self.text(MARGIN + (TEXT_W - cw) * 0.5, y, &line, Font::Italic, 9.5, 0.35);
            }
        }
        self.y -= 10.0;
    }
}

fn build(src: &str, base: &Path, version: &str) -> Doc {
    let mut d = Doc { pages: Vec::new(), images: Vec::new(), y: 0.0, chapter: String::new() };
    // Cover.
    d.new_page();
    d.rect(0.0, H - 250.0, W, 250.0, [0.09, 0.10, 0.13]);
    d.text(MARGIN, H - 130.0, "Stagecraft 3D", Font::Bold, 40.0, 1.0);
    d.text(MARGIN, H - 165.0, "The plain-language manual", Font::Regular, 18.0, 0.85);
    d.text(MARGIN, H - 195.0, &format!("Version {version}  ·  by Doug Rumble"), Font::Regular, 12.0, 0.7);
    d.y = H - 280.0;
    let mut para = String::new();
    let flush = |d: &mut Doc, para: &mut String| {
        if !para.trim().is_empty() {
            d.para(para.trim(), Font::Regular, 11.0, 0.0, 0.1);
            d.y -= 6.0;
        }
        para.clear();
    };
    let mut table: Vec<Vec<String>> = Vec::new();
    for raw in src.lines() {
        let line = raw.trim_end().replace("@version", version);
        let line = if line.trim_start().starts_with("![") { line } else { printable(&line) };
        let t = line.trim();
        if let Some(row) = t.strip_prefix('|') {
            flush(&mut d, &mut para);
            table.push(row.trim_end_matches('|').split('|').map(|c| c.trim().to_string()).collect());
            continue;
        }
        if !table.is_empty() {
            d.table(&std::mem::take(&mut table));
        }
        if t.is_empty() {
            flush(&mut d, &mut para);
        } else if let Some(h) = t.strip_prefix("# ") {
            flush(&mut d, &mut para);
            d.new_page();
            d.chapter = h.to_string();
            d.rect(MARGIN, d.y - 34.0, TEXT_W, 3.0, [0.91, 0.60, 0.20]);
            d.y -= 26.0;
            let y = d.y;
            d.text(MARGIN, y, h, Font::Bold, 22.0, 0.08);
            d.y -= 22.0;
        } else if let Some(h) = t.strip_prefix("## ") {
            flush(&mut d, &mut para);
            d.need(40.0);
            d.y -= 10.0;
            d.para(h, Font::Bold, 14.0, 0.0, 0.12);
            d.y -= 3.0;
        } else if let Some(b) = t.strip_prefix("- ") {
            flush(&mut d, &mut para);
            let lines = wrap(b, Font::Regular, 11.0, TEXT_W - 16.0);
            for (k, l) in lines.iter().enumerate() {
                d.need(15.2);
                d.y -= 15.2;
                let y = d.y;
                if k == 0 {
                    d.text(MARGIN + 3.0, y, "•", Font::Regular, 11.0, 0.3);
                }
                d.text(MARGIN + 16.0, y, l, Font::Regular, 11.0, 0.1);
            }
            d.y -= 2.0;
        } else if let Some(tip) = t.strip_prefix("> ") {
            flush(&mut d, &mut para);
            let lines = wrap(tip, Font::Italic, 10.5, TEXT_W - 24.0);
            let h = lines.len() as f32 * 14.5 + 12.0;
            d.need(h + 6.0);
            d.rect(MARGIN, d.y - h - 2.0, TEXT_W, h, [0.99, 0.95, 0.86]);
            d.rect(MARGIN, d.y - h - 2.0, 3.0, h, [0.91, 0.60, 0.20]);
            d.y -= 6.0;
            for l in lines {
                d.y -= 14.5;
                let y = d.y;
                d.text(MARGIN + 12.0, y, &l, Font::Italic, 10.5, 0.2);
            }
            d.y -= 12.0;
        } else if t.starts_with("![") {
            flush(&mut d, &mut para);
            let cap = t.trim_start_matches("![").split("](").next().map(printable).unwrap_or_default();
            let file = t.split("](").nth(1).map(|s| s.trim_end_matches(')')).unwrap_or("");
            d.image(&base.join(file), &cap);
        } else {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(t);
        }
    }
    flush(&mut d, &mut para);
    d.table(&table);
    d
}

fn write_pdf(d: &Doc, out: &Path, version: &str) -> std::io::Result<()> {
    let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets: Vec<usize> = Vec::new();
    // Object numbers: 1 catalog, 2 pages, 3-5 fonts, 6 info, then images, then page+content pairs.
    let n_img = d.images.len();
    let first_page = 7 + n_img;
    let obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
        offsets.push(pdf.len());
        let n = offsets.len();
        pdf.extend_from_slice(format!("{n} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut pdf, &mut offsets, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: Vec<String> = (0..d.pages.len()).map(|i| format!("{} 0 R", first_page + 2 * i)).collect();
    obj(&mut pdf, &mut offsets, format!("<< /Type /Pages /Count {} /Kids [{}] >>", d.pages.len(), kids.join(" ")).as_bytes());
    for f in ["Helvetica", "Helvetica-Bold", "Helvetica-Oblique"] {
        obj(&mut pdf, &mut offsets, format!("<< /Type /Font /Subtype /Type1 /BaseFont /{f} /Encoding /WinAnsiEncoding >>").as_bytes());
    }
    obj(&mut pdf, &mut offsets, format!("<< /Title (Stagecraft 3D manual) /Author (Doug Rumble) /Subject (Version {version}) /Creator (stagecraft-manual) >>").as_bytes());
    for im in &d.images {
        let mut body = format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", im.w, im.h, im.jpeg.len()).into_bytes();
        body.extend_from_slice(&im.jpeg);
        body.extend_from_slice(b"\nendstream");
        obj(&mut pdf, &mut offsets, &body);
    }
    let total = d.pages.len();
    for (i, p) in d.pages.iter().enumerate() {
        let xo: String = p.images.iter().map(|k| format!("/Im{k} {} 0 R ", 7 + k)).collect();
        obj(
            &mut pdf,
            &mut offsets,
            format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W} {H}] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> /XObject << {xo}>> >> /Contents {} 0 R >>", first_page + 2 * i + 1).as_bytes(),
        );
        let mut ops = p.ops.clone();
        if i > 0 {
            let foot = format!("Stagecraft 3D manual  ·  page {} of {}", i + 1, total);
            let fw = width(&foot, Font::Regular, 8.5);
            ops.extend_from_slice(format!("BT 0.5 g /F1 8.5 Tf {:.1} 30 Td (", (W - fw) * 0.5).as_bytes());
            ops.extend_from_slice(&esc(&foot));
            ops.extend_from_slice(b") Tj ET\n");
        }
        let mut body = format!("<< /Length {} >>\nstream\n", ops.len()).into_bytes();
        body.extend_from_slice(&ops);
        body.extend_from_slice(b"\nendstream");
        obj(&mut pdf, &mut offsets, &body);
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for o in &offsets {
        pdf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R /Info 6 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).as_bytes());
    std::fs::write(out, pdf)
}

fn main() {
    let root: PathBuf = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let src_path = root.join("docs/manual/manual.txt");
    let src = std::fs::read_to_string(&src_path).unwrap_or_else(|e| panic!("can't read {}: {e}", src_path.display()));
    let version = env!("CARGO_PKG_VERSION");
    let doc = build(&src, &root.join("docs/manual"), version);
    let out = root.join("docs/Stagecraft-3D-Manual.pdf");
    write_pdf(&doc, &out, version).expect("can't write the PDF");
    println!("Wrote {} ({} pages, {} pictures)", out.display(), doc.pages.len(), doc.images.len());
    let md = root.join("docs/MANUAL.md");
    std::fs::write(&md, markdown(&src, version)).expect("can't write MANUAL.md");
    println!("Wrote {}", md.display());
}

/// The same manual as Markdown (docs/MANUAL.md), for reading on GitHub.
fn markdown(src: &str, version: &str) -> String {
    let mut out = format!("<!-- Made by tools/manual from docs/manual/manual.txt – edit that file, then run: cargo run -p stagecraft-manual --release -->\n\n# Stagecraft 3D – User & Operator Manual\n\nVersion {version} · by Doug Rumble · also as a [PDF](Stagecraft-3D-Manual.pdf) and inside the app (F1).\n\n");
    let mut in_table = false;
    for raw in src.lines() {
        let line = raw.trim_end().replace("@version", version);
        let t = line.trim_start();
        if let Some(row) = t.strip_prefix('|') {
            out.push_str(t);
            out.push('\n');
            if !in_table {
                // Markdown wants a rule under the heading.
                let n = row.trim_end_matches('|').split('|').count();
                out.push_str(&format!("|{}\n", " --- |".repeat(n)));
            }
            in_table = true;
            continue;
        }
        in_table = false;
        if let Some(h) = t.strip_prefix("# ") {
            out.push_str(&format!("\n## {h}\n"));
        } else if let Some(h) = t.strip_prefix("## ") {
            out.push_str(&format!("\n### {h}\n"));
        } else if let Some(tip) = t.strip_prefix("> ") {
            out.push_str(&format!("> {tip}\n"));
        } else if t.starts_with("![") {
            out.push_str(&t.replace("](images/", "](manual/images/"));
            out.push('\n');
        } else {
            // Keep backslash escapes (\r, \xNN) visible on GitHub.
            out.push_str(&line.replace('\\', "\\\\"));
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_encodes() {
        let l = wrap("one two three four five six seven eight nine ten", Font::Regular, 11.0, 80.0);
        assert!(l.len() > 2 && l.iter().all(|x| width(x, Font::Regular, 11.0) <= 80.0 || !x.contains(' ')));
        assert_eq!(esc("a (b) – c\\"), b"a \\(b\\) \x96 c\\\\".to_vec());
    }

    #[test]
    fn tables_and_icons() {
        assert_eq!(printable("🔗 Link → done"), "Link › done");
        let src = "# C\n\n| Word | Means |\n| box | A box |\n\nAfter.";
        let d = build(src, Path::new("."), "1");
        let ops = String::from_utf8_lossy(&d.pages[1].ops).to_string();
        assert!(ops.contains("(box)") && ops.contains("(A box)") && ops.contains("(After.)"));
        assert!(markdown(src, "1").contains("| Word | Means |\n| --- | --- |\n| box | A box |"));
        // A long table runs on to the next page.
        let long: String = (0..120).map(|i| format!("| w{i} | means {i} |\n")).collect();
        assert!(build(&format!("# C\n\n| a | b |\n{long}"), Path::new("."), "1").pages.len() >= 4);
    }

    #[test]
    fn a_tiny_manual_is_a_valid_looking_pdf() {
        let d = build("# Chapter\n\nHello world.\n\n- a bullet\n> a tip", Path::new("."), "1.2.3");
        let out = std::env::temp_dir().join("stagecraft-manual-test.pdf");
        write_pdf(&d, &out, "1.2.3").unwrap();
        let b = std::fs::read(&out).unwrap();
        assert!(b.starts_with(b"%PDF-1.4") && b.ends_with(b"%%EOF\n"));
        assert_eq!(d.pages.len(), 2);
    }
}
