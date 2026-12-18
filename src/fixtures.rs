// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The lighting library: every fixture, theatrical effect and pyrotechnic device Stagecraft
//! knows, in the categories of the Lights tab. Each model says what kind of thing it is, how it
//! looks, its beam, its lamp (tungsten / LED equivalent), how many cells, whether it takes barn
//! doors, and for effects which device and colours it has.

use crate::model::*;

/// Library categories, in the order of the Lights tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixCat {
    FollowSpots,
    Profiles,
    Spotlights,
    Floodlights,
    Practicals,
    Effects,
    Pyro,
}

impl FixCat {
    pub const ALL: [FixCat; 7] = [FixCat::FollowSpots, FixCat::Profiles, FixCat::Spotlights, FixCat::Floodlights, FixCat::Practicals, FixCat::Effects, FixCat::Pyro];
    pub fn label(self) -> &'static str {
        match self {
            FixCat::FollowSpots => "Follow Spots",
            FixCat::Profiles => "Profiles",
            FixCat::Spotlights => "Spotlights",
            FixCat::Floodlights => "Floodlights",
            FixCat::Practicals => "Practicals and Effects",
            FixCat::Effects => "Theatrical Effects",
            FixCat::Pyro => "Pyrotechnics",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            FixCat::FollowSpots => "🔦",
            FixCat::Profiles => "🎯",
            FixCat::Spotlights => "💡",
            FixCat::Floodlights => "🌅",
            FixCat::Practicals => "🪔",
            FixCat::Effects => "🌫",
            FixCat::Pyro => "🎆",
        }
    }
}

/// What the housing looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Body {
    /// A round lantern `len` long and `rad` in radius.
    Tube(f32, f32),
    /// A long box of cells side by side: width, height, depth.
    Cells(f32, f32, f32),
    /// Anything drawn by its own kind (movers, effects, devices).
    Own,
}

/// A pyrotechnic or stage-effect device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Device {
    #[default]
    Gerb,
    Mine,
    Comet,
    Airburst,
    FlashPot,
    SmokePuff,
    Cookies,
    FlameProjector,
    Fireball,
    LineRocket,
    Maroon,
    Squib,
    Microdet,
    ColdSpark,
    Co2Jet,
    Confetti,
    SilkFlames,
    Laser,
}

pub const SPARKS: &[&str] = &["Red", "Green", "Blue", "Gold", "Silver", "Orange", "Pink", "Purple", "Glitter"];
pub const FLAMES: &[&str] = &["Yellow/Orange", "Red", "Green", "Blue", "White"];
pub const PAPER: &[&str] = &["Black", "White", "Red", "Blue", "Green", "Yellow", "Orange", "Pink", "Purple", "Rainbow"];
pub const METALLIC: &[&str] = &["Gold", "Silver", "Rose Gold", "White", "Black", "Light Blue", "Dark Blue", "Teal", "Green", "Purple", "Magenta", "Red", "Pink", "Orange", "Rainbow"];
pub const MAROONS: &[&str] = &["Micro", "Small", "Medium", "Large", "Giant"];

impl Device {
    pub fn label(self) -> &'static str {
        match self {
            Device::Gerb => "Gerb",
            Device::Mine => "Mine",
            Device::Comet => "Comet",
            Device::Airburst => "Airburst",
            Device::FlashPot => "Flash Pot",
            Device::SmokePuff => "Smoke Puff",
            Device::Cookies => "Coloured Cookies",
            Device::FlameProjector => "Flame Projector",
            Device::Fireball => "Fireball",
            Device::LineRocket => "Line Rocket",
            Device::Maroon => "Maroon",
            Device::Squib => "Squib",
            Device::Microdet => "Microdet",
            Device::ColdSpark => "Cold Spark (non-pyro)",
            Device::Co2Jet => "CO2 Jet (non-pyro)",
            Device::Confetti => "Confetti Cannon (non-pyro)",
            Device::SilkFlames => "Silk Flames",
            Device::Laser => "Laser",
        }
    }
    /// The colours (or effects, or sizes) it comes in.
    pub fn colours(self) -> &'static [&'static str] {
        match self {
            Device::Gerb => &["Silver", "Gold"],
            Device::Mine | Device::Comet => SPARKS,
            Device::Airburst => &["Silver", "White", "Glitter", "Confetti", "Smoke"],
            Device::FlashPot => &["White", "Red", "Green", "Yellow"],
            Device::SmokePuff => &["White", "Red", "Green", "Yellow", "Blue", "Purple", "Black"],
            Device::Cookies => &["Red", "Yellow", "Green", "White", "Grey"],
            Device::FlameProjector | Device::Fireball => FLAMES,
            Device::LineRocket => &["White", "Silver", "Red", "Green", "Blue", "Yellow", "Orange", "Purple", "Pink"],
            Device::Maroon => MAROONS,
            Device::Squib | Device::Microdet | Device::Co2Jet => &[],
            Device::ColdSpark => &["White", "Silver", "Gold"],
            Device::Confetti => PAPER,
            Device::SilkFlames => FLAMES,
            Device::Laser => &["Red", "Green", "Blue", "RGB"],
        }
    }
    /// What the colour list is called.
    pub fn colour_word(self) -> &'static str {
        match self {
            Device::Airburst | Device::Mine | Device::Comet => "Colour / effect",
            Device::Maroon => "Size",
            _ => "Colour",
        }
    }
    /// A real explosive (licensed operator, safety distances), rather than a stage effect.
    pub fn is_pyro(self) -> bool {
        !matches!(self, Device::ColdSpark | Device::Co2Jet | Device::Confetti | Device::SilkFlames | Device::Laser)
    }
    /// Usual safety clearance radius round it (metres) and how high it reaches.
    pub fn clearance(self, e: &Effect) -> (f32, f32) {
        let h = e.height;
        match self {
            Device::Gerb | Device::ColdSpark => (1.5, h + 0.5),
            Device::Mine => (3.0, h + 1.0),
            Device::Comet => (2.0, h + 1.0),
            Device::Airburst => (3.0, 1.0),
            Device::FlashPot => (2.0, 2.5),
            Device::SmokePuff | Device::Cookies => (1.5, 2.0),
            Device::FlameProjector => (3.0, h + 1.0),
            Device::Fireball => (4.0, h + 1.5),
            Device::LineRocket => (1.5, 1.5),
            Device::Maroon => {
                let k = MAROONS.iter().position(|x| *x == e.colour).unwrap_or(2) as f32;
                (2.0 + k * 1.5, 2.0 + k)
            }
            Device::Squib | Device::Microdet => (1.0, 1.0),
            Device::Co2Jet => (2.0, h + 0.5),
            Device::Confetti => (2.0, h),
            Device::SilkFlames | Device::Laser => (0.0, 0.0),
        }
    }
    /// Usual height (metres) and how long it lasts (seconds).
    pub fn usual(self) -> (f32, f32) {
        match self {
            Device::Gerb => (3.0, 5.0),
            Device::ColdSpark => (3.0, 6.0),
            Device::Mine => (8.0, 1.5),
            Device::Comet => (12.0, 2.0),
            Device::Airburst => (1.5, 1.5),
            Device::FlashPot => (2.0, 0.5),
            Device::SmokePuff => (2.0, 3.0),
            Device::Cookies => (2.5, 20.0),
            Device::FlameProjector => (4.0, 2.0),
            Device::Fireball => (5.0, 1.5),
            Device::LineRocket => (0.0, 1.5),
            Device::Maroon => (1.0, 0.3),
            Device::Squib => (0.5, 0.3),
            Device::Microdet => (0.3, 0.2),
            Device::Co2Jet => (6.0, 3.0),
            Device::Confetti => (8.0, 3.0),
            Device::SilkFlames => (1.2, 0.0),
            Device::Laser => (0.0, 0.0),
        }
    }
}

/// How an effect or pyrotechnic device is set.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Effect {
    pub device: Device,
    /// One of `device.colours()` (for confetti, of `PAPER` or `METALLIC`).
    #[serde(default)]
    pub colour: String,
    /// Confetti: metallic instead of paper.
    #[serde(default)]
    pub metallic: bool,
    /// Squib: with a blood pack.
    #[serde(default)]
    pub blood_pack: bool,
    /// How high it goes (metres).
    pub height: f32,
    /// How long it lasts (seconds).
    pub duration: f32,
}

impl Effect {
    pub fn new(device: Device) -> Effect {
        let (height, duration) = device.usual();
        Effect { device, colour: device.colours().first().map(|s| s.to_string()).unwrap_or_default(), metallic: false, blood_pack: false, height, duration }
    }
    /// The colours on offer now (confetti changes with its material).
    pub fn choices(&self) -> &'static [&'static str] {
        if self.device == Device::Confetti && self.metallic {
            METALLIC
        } else {
            self.device.colours()
        }
    }
}

/// The colour of a named effect colour.
pub fn rgb(name: &str) -> [f32; 3] {
    match name {
        "Red" => [1.0, 0.12, 0.08],
        "Green" => [0.2, 1.0, 0.25],
        "Blue" => [0.2, 0.35, 1.0],
        "Light Blue" => [0.5, 0.75, 1.0],
        "Dark Blue" => [0.1, 0.15, 0.6],
        "Gold" => [1.0, 0.75, 0.25],
        "Rose Gold" => [0.95, 0.6, 0.55],
        "Silver" | "Glitter" => [0.92, 0.94, 1.0],
        "White" | "Confetti" => [1.0, 1.0, 1.0],
        "Orange" | "Yellow/Orange" => [1.0, 0.55, 0.12],
        "Yellow" => [1.0, 0.9, 0.2],
        "Pink" => [1.0, 0.45, 0.7],
        "Magenta" => [1.0, 0.15, 0.7],
        "Purple" => [0.6, 0.25, 1.0],
        "Teal" => [0.1, 0.7, 0.7],
        "Black" => [0.06, 0.06, 0.07],
        "Grey" | "Smoke" => [0.55, 0.56, 0.58],
        _ => [1.0, 0.9, 0.75],
    }
}

/// A fixture or device in the library.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub key: &'static str,
    pub name: &'static str,
    pub cat: FixCat,
    pub kind: LightKind,
    /// Usual beam (degrees).
    pub beam: f32,
    /// Lamp: "1.2kW / 250W LED" and so on.
    pub lamp: &'static str,
    pub cells: u8,
    pub body: Body,
    pub dmx: u16,
    /// Takes barn doors.
    pub barn: bool,
    pub device: Option<Device>,
    /// A practical: the library set piece it is (patched into the plot).
    pub piece: Option<&'static str>,
}

const fn m(key: &'static str, name: &'static str, cat: FixCat, kind: LightKind, beam: f32, lamp: &'static str, body: Body, dmx: u16) -> Model {
    Model { key, name, cat, kind, beam, lamp, cells: 1, body, dmx, barn: false, device: None, piece: None }
}
const fn barn(mut x: Model) -> Model {
    x.barn = true;
    x
}
const fn cells(mut x: Model, n: u8) -> Model {
    x.cells = n;
    x
}
const fn dev(key: &'static str, d: Device, cat: FixCat) -> Model {
    let kind = match d {
        Device::Laser => LightKind::Laser,
        Device::SilkFlames => LightKind::SilkFlames,
        _ => LightKind::Pyro,
    };
    Model { key, name: "", cat, kind, beam: 30.0, lamp: "", cells: 1, body: Body::Own, dmx: 1, barn: false, device: Some(d), piece: None }
}
const fn prac(key: &'static str, name: &'static str, piece: &'static str) -> Model {
    Model { key, name, cat: FixCat::Practicals, kind: LightKind::Practical, beam: 90.0, lamp: "practical", cells: 1, body: Body::Own, dmx: 1, barn: false, device: None, piece: Some(piece) }
}

use Body::*;
use FixCat::*;
use LightKind as K;

pub const MODELS: &[Model] = &[
    // Follow Spots
    m("fs-1k2", "1.2kW Follow Spot", FollowSpots, K::FollowSpot, 8.0, "1.2kW HMI / 300W LED", Tube(1.1, 0.16), 0),
    m("fs-2k", "2kW Follow Spot", FollowSpots, K::FollowSpot, 6.0, "2kW HMI / 500W LED", Tube(1.3, 0.19), 0),
    m("fs-led", "LED Follow Spot (short throw)", FollowSpots, K::FollowSpot, 12.0, "350W LED", Tube(0.9, 0.14), 0),
    // Profiles
    m("prof-19", "19° Profile (ERS)", Profiles, K::Profile, 19.0, "750W / 200W LED", Tube(0.7, 0.13), 1),
    m("prof-26", "26° Profile (ERS)", Profiles, K::Profile, 26.0, "750W / 200W LED", Tube(0.6, 0.13), 1),
    m("prof-36", "36° Profile (ERS)", Profiles, K::Profile, 36.0, "750W / 200W LED", Tube(0.55, 0.13), 1),
    m("prof-50", "50° Profile (ERS)", Profiles, K::Profile, 50.0, "750W / 200W LED", Tube(0.5, 0.13), 1),
    m("prof-zoom1530", "15–30° Zoom Profile", Profiles, K::Profile, 22.0, "1.2kW / 300W LED", Tube(0.75, 0.15), 1),
    m("prof-zoom2550", "25–50° Zoom Profile", Profiles, K::Profile, 36.0, "1.2kW / 300W LED", Tube(0.65, 0.15), 1),
    // Spotlights: Fresnels and PCs (barn doors), PAR cans and a pinspot
    barn(m("fres-650", "650W / 150W LED Fresnel", Spotlights, K::Fresnel, 50.0, "650W / 150W LED", Tube(0.28, 0.1), 1)),
    barn(m("fres-1k2", "1.2kW / 250W LED Fresnel", Spotlights, K::Fresnel, 50.0, "1.2kW / 250W LED", Tube(0.34, 0.13), 1)),
    barn(m("fres-2k", "2kW / 400W LED Fresnel", Spotlights, K::Fresnel, 52.0, "2kW / 400W LED", Tube(0.42, 0.17), 1)),
    barn(m("pc-650", "650W / 150W LED PC", Spotlights, K::Pc, 40.0, "650W / 150W LED", Tube(0.28, 0.1), 1)),
    barn(m("pc-1k2", "1.2kW / 250W LED PC", Spotlights, K::Pc, 40.0, "1.2kW / 250W LED", Tube(0.34, 0.13), 1)),
    barn(m("pc-2k", "2kW / 400W LED PC", Spotlights, K::Pc, 42.0, "2kW / 400W LED", Tube(0.42, 0.17), 1)),
    m("par16", "PAR 16", Spotlights, K::Par, 12.0, "50W", Tube(0.13, 0.035), 1),
    m("par38", "PAR 38", Spotlights, K::Par, 30.0, "80W / 12W LED", Tube(0.18, 0.065), 1),
    m("par56", "PAR 56", Spotlights, K::Par, 25.0, "300W / 60W LED", Tube(0.26, 0.095), 1),
    m("par64", "PAR 64", Spotlights, K::Par, 20.0, "1kW / 200W LED", Tube(0.38, 0.12), 1),
    m("pinspot", "Pinspot", Spotlights, K::Par, 5.0, "PAR 36 30W", Tube(0.15, 0.06), 1),
    // Floodlights
    cells(m("cyc-500", "4 x 500W / 100W LED Cyclorama", Floodlights, K::Flood, 90.0, "4 x 500W / 100W LED", Cells(1.0, 0.36, 0.22), 4), 4),
    cells(m("cyc-1k", "4 x 1kW / 200W LED Cyclorama", Floodlights, K::Flood, 90.0, "4 x 1kW / 200W LED", Cells(1.2, 0.42, 0.26), 4), 4),
    cells(m("cyc-2k", "4 x 2kW / 400W LED Cyclorama", Floodlights, K::Flood, 95.0, "4 x 2kW / 400W LED", Cells(1.4, 0.5, 0.3), 4), 4),
    cells(m("gr-500", "4 x 500W / 100W LED Ground Row", Floodlights, K::Flood, 100.0, "4 x 500W / 100W LED", Cells(1.0, 0.24, 0.24), 4), 4),
    cells(m("gr-1k", "4 x 1kW / 200W LED Ground Row", Floodlights, K::Flood, 100.0, "4 x 1kW / 200W LED", Cells(1.2, 0.28, 0.28), 4), 4),
    cells(m("gr-2k", "4 x 2kW / 400W LED Ground Row", Floodlights, K::Flood, 105.0, "4 x 2kW / 400W LED", Cells(1.4, 0.32, 0.32), 4), 4),
    m("flood-500", "1 x 500W / 100W LED Flood", Floodlights, K::Flood, 90.0, "500W / 100W LED", Cells(0.3, 0.28, 0.2), 1),
    m("flood-1k", "1 x 1kW / 200W LED Flood", Floodlights, K::Flood, 90.0, "1kW / 200W LED", Cells(0.36, 0.34, 0.24), 1),
    m("flood-2k", "1 x 2kW / 400W LED Flood", Floodlights, K::Flood, 95.0, "2kW / 400W LED", Cells(0.44, 0.4, 0.28), 1),
    cells(m("batten-500", "4 x 500W / 100W LED Batten Flood", Floodlights, K::Flood, 100.0, "4 x 500W / 100W LED", Cells(1.6, 0.2, 0.18), 4), 4),
    cells(m("batten-1k", "4 x 1kW / 200W LED Batten Flood", Floodlights, K::Flood, 100.0, "4 x 1kW / 200W LED", Cells(1.8, 0.24, 0.2), 4), 4),
    cells(m("batten-2k", "4 x 2kW / 400W LED Batten Flood", Floodlights, K::Flood, 105.0, "4 x 2kW / 400W LED", Cells(2.0, 0.28, 0.22), 4), 4),
    // Practicals and effects lighting
    prac("prac-table", "Table lamp (practical)", "Table lamp"),
    prac("prac-standard", "Standard lamp (practical)", "Standard lamp"),
    prac("prac-chandelier", "Chandelier (practical)", "Chandelier"),
    prac("prac-sconce", "Wall sconce (practical)", "Wall sconce"),
    m("neon", "Neon sign", Practicals, K::Neon, 120.0, "neon / LED flex", Own, 1),
    m("strobe", "Strobe", Practicals, K::Strobe, 90.0, "1500W / LED", Own, 2),
    m("uv", "UV blacklight bar", Practicals, K::Blacklight, 100.0, "UV LED", Own, 1),
    m("mirrorball", "Mirror ball with pinspot", Practicals, K::MirrorBall, 6.0, "pinspot", Own, 1),
    m("ledwash", "LED wash", Practicals, K::LedWash, 55.0, "RGBW LED", Own, 8),
    m("mover-spot", "Moving head spot", Practicals, K::MovingSpot, 18.0, "LED", Own, 16),
    m("mover-beam", "Moving head beam", Practicals, K::MovingBeam, 4.0, "LED", Own, 14),
    // Theatrical effects
    dev("silk", Device::SilkFlames, Effects),
    dev("laser", Device::Laser, Effects),
    m("haze", "Haze", Effects, K::Hazer, 30.0, "hazer", Own, 2),
    m("fog", "Fog", Effects, K::Fogger, 30.0, "fogger", Own, 1),
    // Pyrotechnics and non-pyro stage effects
    dev("gerb", Device::Gerb, Pyro),
    dev("mine", Device::Mine, Pyro),
    dev("comet", Device::Comet, Pyro),
    dev("airburst", Device::Airburst, Pyro),
    dev("flashpot", Device::FlashPot, Pyro),
    dev("smokepuff", Device::SmokePuff, Pyro),
    dev("cookies", Device::Cookies, Pyro),
    dev("flame", Device::FlameProjector, Pyro),
    dev("fireball", Device::Fireball, Pyro),
    dev("linerocket", Device::LineRocket, Pyro),
    dev("maroon", Device::Maroon, Pyro),
    dev("squib", Device::Squib, Pyro),
    dev("microdet", Device::Microdet, Pyro),
    dev("coldspark", Device::ColdSpark, Pyro),
    dev("co2", Device::Co2Jet, Pyro),
    dev("confetti", Device::Confetti, Pyro),
];

impl Model {
    /// Its name in the library.
    pub fn title(&self) -> &'static str {
        match (self.name, self.device) {
            ("", Some(d)) => d.label(),
            (n, _) => n,
        }
    }
}

pub fn find(key: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.key == key)
}

/// The model a light is, if it came from the library.
pub fn of(l: &Light) -> Option<&'static Model> {
    if l.model.is_empty() {
        None
    } else {
        find(&l.model)
    }
}

/// A new light of this model (not yet hung anywhere).
pub fn light(mdl: &Model, n: usize) -> Light {
    let mut l = Light { name: format!("{} {n}", short(mdl)), kind: mdl.kind, beam_deg: mdl.beam, model: mdl.key.into(), ..Default::default() };
    if let Some(d) = mdl.device {
        l.effect = Some(Effect::new(d));
        // Effects wait for their cue; lasers and flames are on so they can be seen.
        l.intensity = if matches!(d, Device::SilkFlames) { 0.8 } else { 0.0 };
        if d == Device::Laser {
            l.color = [0.2, 1.0, 0.25];
            l.effect.as_mut().unwrap().colour = "Green".into();
        }
    }
    if matches!(mdl.kind, K::Hazer | K::Fogger) {
        l.intensity = 0.0;
    }
    if mdl.cells > 1 {
        l.cells = vec![Cell { level: 1.0, color: [1.0, 1.0, 1.0] }; mdl.cells as usize];
    }
    if mdl.barn {
        l.barn = Some(Barn::default());
    }
    l
}

/// A short name for numbering.
pub fn short(mdl: &Model) -> String {
    match mdl.device {
        Some(d) => d.label().split(" (").next().unwrap_or("FX").to_string(),
        None => mdl.title().replace(" (ERS)", "").replace(" (practical)", ""),
    }
}

/// Barn doors on a Fresnel or PC: four doors on a ring that turns about the beam.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Barn {
    /// Turn of the whole ring, degrees (0..360).
    pub rot: f32,
    /// How far each door is swung in across the beam (top, bottom, left, right), degrees:
    /// 0 = open flat, 90 = straight across.
    pub doors: [f32; 4],
    /// Taken off (kept so they go back as they were).
    #[serde(default)]
    pub off: bool,
}

pub const DOORS: [&str; 4] = ["Top", "Bottom", "Left", "Right"];

impl Barn {
    pub fn on(&self) -> bool {
        !self.off
    }
    /// How far the beam reaches towards each door's side, in beam units (1 = the beam's edge,
    /// 0 = the middle): top, bottom, left, right. Open doors don't cut at all.
    pub fn limits(&self) -> [f32; 4] {
        // A door straight across reaches just past the middle of the beam, as a real one does.
        self.doors.map(|a| if self.off { 9.0 } else { 1.2 - 1.25 * (a.clamp(0.0, 90.0) / 90.0) })
    }
    /// Is this point of the beam (s right, t down, in beam units) let through? (The renderer
    /// does the same sum for every point it lights.)
    #[cfg(test)]
    pub fn passes(&self, s: f32, t: f32) -> bool {
        if self.off {
            return true;
        }
        let (sn, cs) = self.rot.to_radians().sin_cos();
        let (u, v) = (s * cs + t * sn, -s * sn + t * cs);
        let [top, bottom, left, right] = self.limits();
        v >= -top && v <= bottom && u >= -left && u <= right
    }
    /// The edge of the beam at angle `a` (radians round, in beam units), trimmed by the doors.
    pub fn trim(&self, a: f32) -> (f32, f32) {
        let (mut s, mut t) = (a.cos(), a.sin());
        if self.off {
            return (s, t);
        }
        let (sn, cs) = self.rot.to_radians().sin_cos();
        let (mut u, mut v) = (s * cs + t * sn, -s * sn + t * cs);
        let [top, bottom, left, right] = self.limits();
        // Scale the ray back until it is inside every door.
        let mut k: f32 = 1.0;
        if v < 0.0 {
            k = k.min(top.max(0.0) / -v);
        }
        if v > 0.0 {
            k = k.min(bottom.max(0.0) / v);
        }
        if u < 0.0 {
            k = k.min(left.max(0.0) / -u);
        }
        if u > 0.0 {
            k = k.min(right.max(0.0) / u);
        }
        u *= k;
        v *= k;
        s = u * cs - v * sn;
        t = u * sn + v * cs;
        (s, t)
    }
}

/// One cell of a multi-cell flood: its level and colour.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cell {
    pub level: f32,
    pub color: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_is_filled_and_every_listed_fixture_is_there() {
        for c in FixCat::ALL {
            assert!(MODELS.iter().filter(|m| m.cat == c).count() >= 3, "{}", c.label());
        }
        for n in [
            "650W / 150W LED Fresnel", "1.2kW / 250W LED Fresnel", "2kW / 400W LED Fresnel", "650W / 150W LED PC", "1.2kW / 250W LED PC", "2kW / 400W LED PC", "PAR 16", "PAR 38", "PAR 56", "PAR 64", "Pinspot",
            "4 x 500W / 100W LED Cyclorama", "4 x 1kW / 200W LED Cyclorama", "4 x 2kW / 400W LED Cyclorama", "4 x 500W / 100W LED Ground Row", "4 x 1kW / 200W LED Ground Row", "4 x 2kW / 400W LED Ground Row",
            "1 x 500W / 100W LED Flood", "1 x 1kW / 200W LED Flood", "1 x 2kW / 400W LED Flood", "4 x 500W / 100W LED Batten Flood", "4 x 1kW / 200W LED Batten Flood", "4 x 2kW / 400W LED Batten Flood",
            "Silk Flames", "Laser", "Haze", "Fog", "Gerb", "Mine", "Comet", "Airburst", "Flash Pot", "Smoke Puff", "Coloured Cookies", "Flame Projector", "Fireball", "Line Rocket", "Maroon", "Squib", "Microdet",
            "Cold Spark (non-pyro)", "CO2 Jet (non-pyro)", "Confetti Cannon (non-pyro)",
        ] {
            assert!(MODELS.iter().any(|m| m.title() == n), "{n}");
        }
        // Every Fresnel and PC takes barn doors; four-cell floods have four cells.
        assert!(MODELS.iter().filter(|m| matches!(m.kind, K::Fresnel | K::Pc)).all(|m| m.barn));
        assert!(MODELS.iter().filter(|m| m.name.starts_with("4 x")).all(|m| m.cells == 4));
        let mut keys: Vec<&str> = MODELS.iter().map(|m| m.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), MODELS.len());
    }

    #[test]
    fn colours_as_listed() {
        assert_eq!(Device::Gerb.colours(), ["Silver", "Gold"]);
        assert_eq!(Device::Mine.colours().len(), 9);
        assert_eq!(Device::SmokePuff.colours().len(), 7);
        assert_eq!(Device::Laser.colours(), ["Red", "Green", "Blue", "RGB"]);
        assert_eq!(PAPER.len(), 10);
        assert_eq!(METALLIC.len(), 15);
        let mut e = Effect::new(Device::Confetti);
        assert_eq!(e.choices().len(), 10);
        e.metallic = true;
        assert_eq!(e.choices().len(), 15);
        assert_eq!(Device::Maroon.colours(), MAROONS);
        assert!(!Device::ColdSpark.is_pyro() && Device::Gerb.is_pyro());
    }

    #[test]
    fn barn_doors_trim_the_beam() {
        let mut b = Barn::default();
        assert!(b.passes(0.95, 0.0) && b.passes(0.0, -0.95), "open doors cut nothing");
        b.doors[3] = 90.0; // right door straight across
        assert!(!b.passes(0.5, 0.0) && b.passes(-0.5, 0.0));
        let (s, _) = b.trim(0.0);
        assert!(s.abs() < 0.01, "the edge on the right is pulled in to the middle: {s}");
        // Turn the ring half round: the right door is now on the left.
        b.rot = 180.0;
        assert!(b.passes(0.5, 0.0) && !b.passes(-0.5, 0.0));
        b.off = true;
        assert!(b.passes(-0.5, 0.0));
    }

    #[test]
    fn a_cue_remembers_barn_doors_and_a_fixture_saves() {
        let m = find("fres-1k2").unwrap();
        let mut l = light(m, 1);
        assert!(crate::lightpose::posed(&l), "a Fresnel with doors goes in cues with its doors");
        l.barn.as_mut().unwrap().doors = [10.0, 20.0, 30.0, 40.0];
        l.barn.as_mut().unwrap().rot = 45.0;
        let pose = crate::lightpose::of(&l);
        let mut other = light(m, 2);
        crate::lightpose::set(&mut other, &pose);
        assert_eq!(other.barn, l.barn);
        let back: Light = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(back, l);
        let g = light(find("confetti").unwrap(), 1);
        assert_eq!(g.effect.as_ref().unwrap().device, Device::Confetti);
        assert_eq!(light(find("cyc-2k").unwrap(), 1).cells.len(), 4);
    }
}
