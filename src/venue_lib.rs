// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! "My venues": theatres you add, kept on this computer (one `.venue.json` file each in the
//! settings folder), plus import / export of `.venue.json` files and reading stage
//! measurements out of pasted text (a tech spec, an email, a web page).

use crate::model::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A venue file: the venue, and optionally its house rig (fly lines, lighting and the
/// rigging you added), so the whole theatre comes back the way you saved it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VenueFile {
    pub app: String,
    pub kind: String,
    pub version: u32,
    pub venue: Venue,
    #[serde(default)]
    pub rig: Vec<RigItem>,
    #[serde(default)]
    pub battens: Option<Vec<Batten>>,
    #[serde(default)]
    pub lights: Option<Vec<Light>>,
}

impl VenueFile {
    pub fn new(venue: Venue) -> Self {
        VenueFile { app: "Stagecraft 3D".into(), kind: "venue".into(), version: 1, venue, rig: Vec::new(), battens: None, lights: None }
    }
    pub fn has_rig(&self) -> bool {
        !self.rig.is_empty() || self.battens.is_some() || self.lights.is_some()
    }
}

/// Folder the saved venues live in.
pub fn dir() -> Option<PathBuf> {
    crate::startup::settings_dir().map(|d| d.join("venues"))
}

/// A file-name-safe key from a venue name.
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('_') && !s.is_empty() {
            s.push('_');
        }
    }
    let s = s.trim_end_matches('_').to_string();
    if s.is_empty() {
        "venue".into()
    } else {
        s
    }
}

/// A key for a new user venue that doesn't clash with any existing key.
pub fn unique_key(name: &str, taken: &[String]) -> String {
    let base = format!("user_{}", slug(name));
    let mut k = base.clone();
    let mut n = 2;
    while taken.iter().any(|t| *t == k) {
        k = format!("{base}_{n}");
        n += 1;
    }
    k
}

pub fn to_json(vf: &VenueFile) -> Result<String, String> {
    serde_json::to_string_pretty(vf).map_err(|e| e.to_string())
}

/// Read a venue file; a plain Venue (without the wrapper) is accepted too.
pub fn from_json(text: &str) -> Result<VenueFile, String> {
    match serde_json::from_str::<VenueFile>(text) {
        Ok(v) => Ok(v),
        Err(e) => serde_json::from_str::<Venue>(text).map(VenueFile::new).map_err(|_| format!("Not a Stagecraft venue file ({e})")),
    }
}

/// Every venue saved on this computer, sorted by name.
pub fn load_all() -> Vec<VenueFile> {
    let Some(d) = dir() else { return Vec::new() };
    let Ok(rd) = std::fs::read_dir(&d) else { return Vec::new() };
    let mut out: Vec<VenueFile> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".venue.json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| from_json(&t).ok())
        .collect();
    out.sort_by(|a, b| a.venue.name.to_lowercase().cmp(&b.venue.name.to_lowercase()));
    out
}

pub fn save(vf: &VenueFile) -> Result<PathBuf, String> {
    let d = dir().ok_or("No settings folder on this computer")?;
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let path = d.join(format!("{}.venue.json", vf.venue.key));
    std::fs::write(&path, to_json(vf)?).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn delete(key: &str) -> Result<(), String> {
    let d = dir().ok_or("No settings folder on this computer")?;
    let path = d.join(format!("{key}.venue.json"));
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Open a web search for the venue's technical specifications in the computer's browser
/// (only when you ask; the app itself never needs the internet).
pub fn open_web_search(name: &str, location: &str) -> Result<(), String> {
    let q = format!("{name} {location} theatre technical specifications stage dimensions");
    let mut enc = String::new();
    for b in q.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => enc.push(b as char),
            b' ' => enc.push('+'),
            _ => enc.push_str(&format!("%{b:02X}")),
        }
    }
    let url = format!("https://duckduckgo.com/?q={enc}");
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

/// One measurement found in pasted text.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub field: &'static str,
    pub label: &'static str,
    pub value: f32,
    /// The text it came from.
    pub source: String,
}

/// Numbers (with their unit, in metres where it's a length) on a line of text.
fn numbers(line: &str) -> Vec<(f32, &'static str)> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !(b[i - 1].is_ascii_alphabetic())) {
            let start = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.' || (b[i] == b',' && i + 3 < b.len() && b[i + 1..i + 4].iter().all(|c| c.is_ascii_digit()))) {
                i += 1;
            }
            let txt: String = line[start..i].chars().filter(|c| *c != ',').collect();
            let Ok(v) = txt.trim_end_matches('.').parse::<f32>() else { continue };
            let rest = line[i..].trim_start().to_lowercase();
            let unit = if rest.starts_with("mm") {
                "mm"
            } else if rest.starts_with("cm") {
                "cm"
            } else if rest.starts_with('m') && !rest.starts_with("mo") && !rest.starts_with("mi") {
                "m"
            } else if rest.starts_with("ft") || rest.starts_with("feet") || rest.starts_with('\'') || rest.starts_with('’') {
                "ft"
            } else if rest.starts_with('°') || rest.starts_with("deg") {
                "deg"
            } else {
                ""
            };
            let m = match unit {
                "mm" => v / 1000.0,
                "cm" => v / 100.0,
                "ft" => v * 0.3048,
                _ => v,
            };
            out.push((m, unit));
        } else {
            i += 1;
        }
    }
    out
}

/// Pull stage measurements out of text such as a venue's technical specification.
/// Each line is matched on its words ("proscenium width 10.5 m", "Grid height: 15,200mm",
/// "Seating capacity 402"). Lengths without a unit are read as metres, or millimetres
/// when the number is over 100.
pub fn parse_spec_text(text: &str) -> Vec<Found> {
    // (field, label, words that must appear, words that must not, is a length)
    const RULES: &[(&str, &str, &[&str], &[&str], bool)] = &[
        ("pros_width", "Opening width", &["pros", "width"], &[], true),
        ("pros_width", "Opening width", &["opening", "width"], &["height"], true),
        ("pros_height", "Opening height", &["pros", "height"], &[], true),
        ("pros_height", "Opening height", &["opening", "height"], &[], true),
        ("stage_depth", "Stage depth", &["depth"], &["pit", "apron", "forestage", "wing", "lift", "trap"], true),
        ("wing_width", "Wing width", &["wing"], &[], true),
        ("apron_depth", "Apron / forestage", &["apron"], &[], true),
        ("apron_depth", "Apron / forestage", &["forestage"], &[], true),
        ("grid_height", "Grid height", &["grid"], &[], true),
        ("fly_lines", "Fly lines", &["fly", "line"], &["dimmer", "power", "height", "gallery"], false),
        ("fly_lines", "Fly lines", &["lineset"], &["length"], false),
        ("fly_lines", "Fly lines", &["line set"], &["length"], false),
        ("capacity", "Seats", &["seat"], &[], false),
        ("capacity", "Seats", &["capacity"], &[], false),
        ("rake_deg", "Stage rake", &["rake"], &["auditorium", "seating", "house"], false),
        ("pit_width", "Pit width", &["pit", "width"], &[], true),
        ("pit_depth", "Pit depth", &["pit", "depth"], &[], true),
        ("revolve_diameter", "Revolve diameter", &["revolve"], &[], true),
        ("stage_height", "Stage height above house", &["stage", "height"], &["pros", "opening", "grid", "fly"], true),
    ];
    let mut out: Vec<Found> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        let low = line.to_lowercase();
        let nums = numbers(line);
        if nums.is_empty() {
            continue;
        }
        for (field, label, must, not, is_len) in RULES {
            if out.iter().any(|f| f.field == *field) {
                continue;
            }
            if !must.iter().all(|w| low.contains(w)) || not.iter().any(|w| low.contains(w)) {
                continue;
            }
            // A "width x depth" line gives the first number to width.
            let (mut v, unit) = nums[0];
            if *is_len && unit.is_empty() && v > 100.0 {
                v /= 1000.0;
            }
            if *field == "stage_depth" && low.contains("width") && nums.len() > 1 {
                v = nums[1].0;
                if nums[1].1.is_empty() && v > 100.0 {
                    v /= 1000.0;
                }
            }
            let ok = if *is_len { (0.1..80.0).contains(&v) } else { v >= 0.0 && v < 20000.0 };
            if ok {
                out.push(Found { field, label, value: v, source: line.chars().take(90).collect() });
            }
        }
    }
    out
}

/// Put found measurements into a venue.
pub fn apply_found(v: &mut Venue, found: &[Found]) {
    for f in found {
        let x = f.value;
        match f.field {
            "pros_width" => v.pros_width = x.clamp(2.0, 30.0),
            "pros_height" => v.pros_height = x.clamp(2.0, 15.0),
            "stage_depth" => v.stage_depth = x.clamp(2.0, 30.0),
            "wing_width" => v.wing_width = x.clamp(0.0, 15.0),
            "apron_depth" => v.apron_depth = x.clamp(0.0, 6.0),
            "grid_height" => v.grid_height = x.clamp(4.0, 40.0),
            "fly_lines" => v.fly_lines = x as u32,
            "capacity" => v.capacity = (x as u32).clamp(20, 3000),
            "rake_deg" => v.rake_deg = x.clamp(0.0, 6.0),
            "pit_width" => {
                v.has_pit = true;
                v.pit_width = x.clamp(2.0, 25.0)
            }
            "pit_depth" => {
                v.has_pit = true;
                v.pit_depth = x.clamp(1.0, 8.0)
            }
            "revolve_diameter" => {
                v.has_revolve = true;
                v.revolve_diameter = x.clamp(2.0, 20.0)
            }
            "stage_height" => v.stage_height = x.clamp(0.0, 2.0),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_typical_tech_spec() {
        let spec = "STAGE\nProscenium width: 10.5 m\nProscenium height 6,400mm\nStage depth (setting line to back wall) 9.2m\n\
                    Wing space SL 4 m\nGrid height 15200\nFly lines: 28 single purchase counterweight\nSeating capacity 402\nOrchestra pit width 9 m";
        let f = parse_spec_text(spec);
        let get = |k: &str| f.iter().find(|x| x.field == k).map(|x| x.value);
        assert_eq!(get("pros_width"), Some(10.5));
        assert!((get("pros_height").unwrap() - 6.4).abs() < 1e-4);
        assert_eq!(get("stage_depth"), Some(9.2));
        assert_eq!(get("wing_width"), Some(4.0));
        assert!((get("grid_height").unwrap() - 15.2).abs() < 1e-4);
        assert_eq!(get("fly_lines"), Some(28.0));
        assert_eq!(get("capacity"), Some(402.0));
        assert_eq!(get("pit_width"), Some(9.0));
        let mut v = crate::venues::presets().pop().unwrap();
        apply_found(&mut v, &f);
        assert_eq!(v.capacity, 402);
        assert!(v.has_pit);
    }

    #[test]
    fn feet_are_converted() {
        let f = parse_spec_text("Proscenium opening width 36 ft");
        assert!((f[0].value - 10.9728).abs() < 1e-3);
    }

    #[test]
    fn venue_files_round_trip_and_keys_are_unique() {
        let mut v = crate::venues::presets().remove(0);
        v.key = unique_key("St Mary's Hall!", &["user_st_mary_s_hall".to_string()]);
        assert_eq!(v.key, "user_st_mary_s_hall_2");
        let vf = VenueFile::new(v);
        let back = from_json(&to_json(&vf).unwrap()).unwrap();
        assert_eq!(back.venue.key, vf.venue.key);
        // A bare venue (no wrapper) is accepted too.
        let bare = serde_json::to_string(&vf.venue).unwrap();
        assert_eq!(from_json(&bare).unwrap().venue.name, vf.venue.name);
    }
}
