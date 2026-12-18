// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The recipe: what to build, in settings a person can read and change. All lengths are metres.

use crate::curves::{arc_box, radius};
use crate::kinds::{default_finish, default_size, Base, Style, Tag};
use serde::{Deserialize, Serialize};

/// Smallest and largest size of anything generated (metres).
pub const MIN_SIZE: f32 = 0.05;
pub const MAX_SIZE: f32 = 30.0;

/// A side of an object, as seen from the front (the audience's side).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Face {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
}

impl Face {
    pub const WALLS: [Face; 4] = [Face::Front, Face::Back, Face::Left, Face::Right];
    pub fn label(self) -> &'static str {
        match self {
            Face::Front => "front",
            Face::Back => "back",
            Face::Left => "left",
            Face::Right => "right",
            Face::Top => "top",
            Face::Bottom => "bottom",
        }
    }
    pub fn is_wall(self) -> bool {
        Face::WALLS.contains(&self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishKind {
    Wood,
    Timber,
    Brick,
    Stone,
    Plaster,
    Painted,
    Metal,
    Steel,
    Fabric,
    Curtain,
    Glass,
    Canvas,
    Velour,
    Bark,
    Foliage,
}

impl FinishKind {
    pub const ALL: [FinishKind; 15] = [
        FinishKind::Painted,
        FinishKind::Wood,
        FinishKind::Timber,
        FinishKind::Brick,
        FinishKind::Stone,
        FinishKind::Plaster,
        FinishKind::Metal,
        FinishKind::Steel,
        FinishKind::Fabric,
        FinishKind::Curtain,
        FinishKind::Glass,
        FinishKind::Canvas,
        FinishKind::Velour,
        FinishKind::Bark,
        FinishKind::Foliage,
    ];
    pub fn label(self) -> &'static str {
        match self {
            FinishKind::Wood => "Wood",
            FinishKind::Timber => "Timber",
            FinishKind::Brick => "Brick",
            FinishKind::Stone => "Stone",
            FinishKind::Plaster => "Plaster",
            FinishKind::Painted => "Painted",
            FinishKind::Metal => "Metal",
            FinishKind::Steel => "Steel",
            FinishKind::Fabric => "Fabric",
            FinishKind::Curtain => "Curtain",
            FinishKind::Glass => "Glass",
            FinishKind::Canvas => "Canvas / muslin",
            FinishKind::Velour => "Velour",
            FinishKind::Bark => "Bark",
            FinishKind::Foliage => "Leaves",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            FinishKind::Wood => [156, 112, 72],
            FinishKind::Timber => [140, 96, 60],
            FinishKind::Brick => [158, 80, 62],
            FinishKind::Stone => [160, 155, 145],
            FinishKind::Plaster => [224, 216, 200],
            FinishKind::Painted => [198, 188, 164],
            FinishKind::Metal => [150, 152, 160],
            FinishKind::Steel => [118, 124, 134],
            FinishKind::Fabric => [134, 84, 92],
            FinishKind::Curtain => [124, 26, 36],
            FinishKind::Glass => [170, 205, 225],
            FinishKind::Canvas => [222, 212, 190],
            FinishKind::Velour => [124, 26, 36],
            FinishKind::Bark => [92, 70, 52],
            FinishKind::Foliage => [78, 122, 58],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finish {
    pub kind: FinishKind,
    pub color: [u8; 3],
}

impl Finish {
    pub fn of(kind: FinishKind) -> Finish {
        Finish { kind, color: kind.color() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpeningKind {
    /// A doorway with a hinged door in it.
    Door,
    /// A doorway you can walk through (no door).
    Doorway,
    Window,
    /// A plain hole.
    Cutout,
    /// A doorway with a drape hung in it.
    Curtain,
    /// A round window.
    Rose,
    /// Two hinged flats filling the side, hinged on the jambs and meeting in the middle.
    FlatDoors,
}

impl OpeningKind {
    pub const ALL: [OpeningKind; 7] = [OpeningKind::Door, OpeningKind::FlatDoors, OpeningKind::Doorway, OpeningKind::Window, OpeningKind::Rose, OpeningKind::Cutout, OpeningKind::Curtain];
    pub fn label(self) -> &'static str {
        match self {
            OpeningKind::Door => "Door",
            OpeningKind::Doorway => "Doorway",
            OpeningKind::Window => "Window",
            OpeningKind::Cutout => "Opening",
            OpeningKind::Curtain => "Curtained doorway",
            OpeningKind::Rose => "Rose window",
            OpeningKind::FlatDoors => "Double flat doors",
        }
    }
    /// Usual width, height and height off the floor.
    pub fn default_size(self) -> (f32, f32, f32) {
        match self {
            OpeningKind::Door => (0.8, 2.0, 0.0),
            OpeningKind::Doorway | OpeningKind::Curtain => (0.9, 2.05, 0.0),
            OpeningKind::Window => (0.8, 0.9, 1.0),
            OpeningKind::Cutout => (0.8, 0.8, 0.9),
            OpeningKind::Rose => (1.2, 1.2, 1.3),
            // Made to fill the whole side when it is fitted.
            OpeningKind::FlatDoors => (30.0, 30.0, 0.0),
        }
    }
}

/// A door, window or hole cut into a wall.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub kind: OpeningKind,
    pub face: Face,
    pub w: f32,
    pub h: f32,
    /// Sideways from the middle of the wall (+ = right, looking at that wall from outside).
    pub x: f32,
    /// Height of its bottom edge off the floor.
    pub sill: f32,
    /// A rounded (arched) top.
    #[serde(default)]
    pub arched: bool,
    /// A frame (jambs and head) round it.
    #[serde(default)]
    pub frame: bool,
    /// Two door leaves instead of one.
    #[serde(default)]
    pub double: bool,
    /// How far the door stands open, in degrees.
    #[serde(default)]
    pub open_deg: f32,
    /// Finish of the door leaf or drape (None = the usual one).
    #[serde(default)]
    pub finish: Option<Finish>,
    /// Shutters either side of it.
    #[serde(default)]
    pub shutters: bool,
    /// How deep the lining behind it goes, to make the wall look thick.
    #[serde(default)]
    pub reveal: f32,
    /// Doors and flats swing in (towards the back of the wall) instead of out.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inward: bool,
    /// Double doors and flats: the left leaf's share of the width (0.5 = halves).
    #[serde(default = "half", skip_serializing_if = "is_half")]
    pub split: f32,
    /// How far the right leaf stands open (None = as far as the left, `open_deg`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_right: Option<f32>,
}

fn is_false(b: &bool) -> bool {
    !*b
}
fn half() -> f32 {
    0.5
}
fn is_half(x: &f32) -> bool {
    (*x - 0.5).abs() < 1e-6
}

impl Opening {
    pub fn new(kind: OpeningKind, face: Face) -> Opening {
        let (w, h, sill) = kind.default_size();
        Opening { kind, face, w, h, x: 0.0, sill, arched: false, frame: matches!(kind, OpeningKind::Door | OpeningKind::Window), double: kind == OpeningKind::FlatDoors, open_deg: 0.0, finish: None, shutters: false, reveal: 0.0, inward: false, split: 0.5, open_right: None }
    }
    /// How far each leaf stands open: left, right.
    pub fn leaf_open(&self) -> (f32, f32) {
        (self.open_deg, self.open_right.unwrap_or(self.open_deg))
    }
    pub fn label(&self) -> String {
        if self.arched && self.kind == OpeningKind::Doorway {
            return "Archway".into();
        }
        let n = if self.kind == OpeningKind::Door && self.double { "Double doors" } else { self.kind.label() };
        if self.arched {
            format!("Arched {}", n.to_lowercase())
        } else {
            n.to_string()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoofKind {
    /// Triangular, house-style: two slopes meeting at a ridge.
    Gable,
    /// Four slopes.
    Hip,
    /// Four slopes meeting at a point.
    Pyramid,
    Flat,
    /// One slope, high at the back.
    Sloped,
    /// Round and pointed, for towers and columns.
    Cone,
}

impl RoofKind {
    pub const ALL: [RoofKind; 6] = [RoofKind::Gable, RoofKind::Hip, RoofKind::Pyramid, RoofKind::Flat, RoofKind::Sloped, RoofKind::Cone];
    pub fn label(self) -> &'static str {
        match self {
            RoofKind::Gable => "Triangular (gable) roof",
            RoofKind::Hip => "Hip roof",
            RoofKind::Pyramid => "Pyramid roof",
            RoofKind::Flat => "Flat roof",
            RoofKind::Sloped => "Sloped roof",
            RoofKind::Cone => "Cone roof",
        }
    }
    pub fn default_pitch(self) -> f32 {
        match self {
            RoofKind::Gable => 40.0,
            RoofKind::Hip => 35.0,
            RoofKind::Pyramid => 45.0,
            RoofKind::Flat => 0.0,
            RoofKind::Sloped => 12.0,
            RoofKind::Cone => 55.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roof {
    pub kind: RoofKind,
    /// Steepness in degrees.
    pub pitch: f32,
    /// How far it sticks out past the walls.
    pub overhang: f32,
    pub thick: f32,
    /// Gable roofs: the ridge runs left to right (the triangles face left and right) instead of
    /// front to back (a triangle faces the audience).
    #[serde(default)]
    pub ridge_across: bool,
    pub finish: Finish,
}

impl Roof {
    pub fn new(kind: RoofKind) -> Roof {
        Roof { kind, pitch: kind.default_pitch(), overhang: 0.1, thick: 0.05, ridge_across: false, finish: Finish { kind: FinishKind::Painted, color: [122, 62, 50] } }
    }
}

/// Where an extra part goes, next to the first part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// Beside everything so far.
    Beside,
    OnTop,
    Front,
    Back,
    Left,
    Right,
    Corners,
}

impl Place {
    pub const ALL: [Place; 7] = [Place::Beside, Place::OnTop, Place::Front, Place::Back, Place::Left, Place::Right, Place::Corners];
    pub fn label(self) -> &'static str {
        match self {
            Place::Beside => "beside it",
            Place::OnTop => "on top",
            Place::Front => "in front",
            Place::Back => "at the back",
            Place::Left => "on the left",
            Place::Right => "on the right",
            Place::Corners => "at the corners",
        }
    }
}

/// Which side of a flight has a railing, as you walk up it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RailSide {
    #[default]
    Both,
    Left,
    Right,
}

impl RailSide {
    pub const ALL: [RailSide; 3] = [RailSide::Both, RailSide::Left, RailSide::Right];
    pub fn label(self) -> &'static str {
        match self {
            RailSide::Both => "both sides",
            RailSide::Left => "left side",
            RailSide::Right => "right side",
        }
    }
    /// Is there a railing on this side (-1 = left, 1 = right, as you climb)?
    pub fn has(self, side: i8) -> bool {
        match self {
            RailSide::Both => true,
            RailSide::Left => side < 0,
            RailSide::Right => side > 0,
        }
    }
}

/// What a stair railing looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RailStyle {
    /// A timber handrail on slim iron balusters.
    #[default]
    Modern,
    /// Turned timber balusters and square newel posts with caps: a period banister.
    Turned,
    /// Steel pipe, a top rail and a knee rail on posts: backstage and escape stairs.
    Pipe,
}

impl RailStyle {
    pub const ALL: [RailStyle; 3] = [RailStyle::Turned, RailStyle::Modern, RailStyle::Pipe];
    pub fn label(self) -> &'static str {
        match self {
            RailStyle::Turned => "Traditional turned",
            RailStyle::Modern => "Modern rail",
            RailStyle::Pipe => "Stage pipe",
        }
    }
}

/// Where a flat is hinged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HingeEdge {
    /// Not hinged: it stands still.
    #[default]
    None,
    /// One flat, hinged on its left edge (seen from the front).
    Left,
    /// One flat, hinged on its right edge.
    Right,
    /// Two flats hinged together down the middle: a book flat.
    Centre,
    /// Two flats hinged on their outside edges, meeting in the middle like doors.
    Pair,
}

impl HingeEdge {
    pub const ALL: [HingeEdge; 5] = [HingeEdge::None, HingeEdge::Left, HingeEdge::Right, HingeEdge::Centre, HingeEdge::Pair];
    pub fn label(self) -> &'static str {
        match self {
            HingeEdge::None => "not hinged",
            HingeEdge::Left => "left edge",
            HingeEdge::Right => "right edge",
            HingeEdge::Centre => "centre fold (book flat)",
            HingeEdge::Pair => "both edges, meeting in the middle",
        }
    }
}

/// A wallpaper or wall treatment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paper {
    #[default]
    None,
    Damask,
    Floral,
    Striped,
    Brick,
    Wainscot,
    Plaster,
    Peeling,
    Paint,
}

impl Paper {
    pub const ALL: [Paper; 9] = [Paper::None, Paper::Damask, Paper::Floral, Paper::Striped, Paper::Brick, Paper::Wainscot, Paper::Plaster, Paper::Peeling, Paper::Paint];
    pub fn label(self) -> &'static str {
        match self {
            Paper::None => "none",
            Paper::Damask => "Victorian damask",
            Paper::Floral => "Floral vintage",
            Paper::Striped => "Striped parlour",
            Paper::Brick => "Brick veneer",
            Paper::Wainscot => "Wood wainscoting",
            Paper::Plaster => "Plaster",
            Paper::Peeling => "Peeling aged wallpaper",
            Paper::Paint => "Solid scenic paint",
        }
    }
    /// Its usual main and accent colours.
    pub fn colours(self) -> ([u8; 3], [u8; 3]) {
        match self {
            Paper::None | Paper::Paint => ([150, 130, 104], [118, 100, 80]),
            Paper::Damask => ([122, 30, 42], [186, 140, 80]),
            Paper::Floral => ([226, 214, 186], [176, 92, 104]),
            Paper::Striped => ([214, 200, 160], [96, 116, 82]),
            Paper::Brick => ([156, 78, 60], [204, 196, 182]),
            Paper::Wainscot => ([206, 196, 170], [120, 80, 50]),
            Paper::Plaster => ([224, 214, 194], [196, 184, 160]),
            Paper::Peeling => ([150, 158, 120], [214, 204, 184]),
        }
    }
}

/// Which faces get the wallpaper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperSide {
    /// Inside a box, on the front of a flat.
    #[default]
    Usual,
    Inside,
    Outside,
    Both,
}

impl PaperSide {
    pub const ALL: [PaperSide; 4] = [PaperSide::Usual, PaperSide::Inside, PaperSide::Outside, PaperSide::Both];
    pub fn label(self) -> &'static str {
        match self {
            PaperSide::Usual => "usual (inside a box, front of a flat)",
            PaperSide::Inside => "inside / back",
            PaperSide::Outside => "outside / front",
            PaperSide::Both => "both sides",
        }
    }
    /// (inside, outside) for a box (`boxed`) or a flat.
    pub fn faces(self, boxed: bool) -> (bool, bool) {
        match self {
            PaperSide::Usual => (boxed, !boxed),
            PaperSide::Inside => (true, false),
            PaperSide::Outside => (false, true),
            PaperSide::Both => (true, true),
        }
    }
}

/// Set dressing on a flat, box or stairs: wallpaper and greenery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dressing {
    #[serde(default)]
    pub paper: Paper,
    #[serde(default = "paper_main")]
    pub color: [u8; 3],
    #[serde(default = "paper_accent")]
    pub accent: [u8; 3],
    /// Size of the pattern (1 = usual).
    #[serde(default = "usual")]
    pub scale: f32,
    #[serde(default)]
    pub side: PaperSide,
    /// Potted plants either side of the way in.
    #[serde(default)]
    pub potted: bool,
    /// Window boxes under the windows.
    #[serde(default)]
    pub window_boxes: bool,
    /// Ivy and hanging vines draped along the top edge.
    #[serde(default)]
    pub ivy: bool,
    /// Ferns and shrubs along the foot.
    #[serde(default)]
    pub ferns: bool,
}

fn paper_main() -> [u8; 3] {
    Paper::Damask.colours().0
}
fn paper_accent() -> [u8; 3] {
    Paper::Damask.colours().1
}

impl Default for Dressing {
    fn default() -> Self {
        Dressing { paper: Paper::None, color: paper_main(), accent: paper_accent(), scale: 1.0, side: PaperSide::Usual, potted: false, window_boxes: false, ivy: false, ferns: false }
    }
}

impl Dressing {
    pub fn is_bare(&self) -> bool {
        self.paper == Paper::None && !self.potted && !self.window_boxes && !self.ivy && !self.ferns
    }
    /// Change the wallpaper, with that paper's usual colours.
    pub fn set_paper(&mut self, p: Paper) {
        self.paper = p;
        (self.color, self.accent) = p.colours();
    }
    /// Plants of any kind.
    pub fn has_plants(&self) -> bool {
        self.potted || self.window_boxes || self.ivy || self.ferns
    }
}

/// One part of an object: a box, a wall, a flight of stairs…
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub base: Base,
    /// What the person called it ("House", "Riser"…).
    pub label: String,
    /// Width (across), depth (front to back) and height, not counting a roof.
    pub w: f32,
    pub d: f32,
    pub h: f32,
    /// How many of it.
    pub count: u32,
    /// Walls with a space inside (boxes).
    #[serde(default)]
    pub hollow: bool,
    pub wall_t: f32,
    /// Sides left out altogether.
    #[serde(default)]
    pub open: Vec<Face>,
    #[serde(default)]
    pub openings: Vec<Opening>,
    #[serde(default)]
    pub roof: Option<Roof>,
    /// Size of a bevelled top edge (0 = square).
    #[serde(default)]
    pub bevel: f32,
    /// Stairs: number of treads.
    #[serde(default)]
    pub treads: u32,
    pub finish: Finish,
    pub place: Place,
    /// The variety: an oak or a pine, a sky or a city…
    #[serde(default)]
    pub style: Style,
    /// How far round it bends, in degrees (0 = straight).
    #[serde(default)]
    pub arc: f32,
    /// Bulges towards the audience instead of away.
    #[serde(default)]
    pub convex: bool,
    /// How thick the leaves grow, or how many stars there are (1 = usual).
    #[serde(default = "usual")]
    pub density: f32,
    /// How full the folds of a curtain are (0 = flat, 1 = usual).
    #[serde(default = "usual")]
    pub pleats: f32,
    /// 1 = solid; lower is see-through (scrim, gauze).
    #[serde(default = "usual")]
    pub opacity: f32,
    /// Height of its bottom edge off the stage, for things hung overhead.
    #[serde(default)]
    pub hang: f32,
    /// Handrails.
    #[serde(default)]
    pub rail: bool,
    /// A moulding along the top.
    #[serde(default)]
    pub cornice: bool,
    /// Panelling along the bottom (wainscoting).
    #[serde(default)]
    pub dado: bool,
    /// Which of many it is: the same number always grows the same tree.
    #[serde(default)]
    pub seed: u32,
    /// Named architecture: which piece it is ("mansard roof").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub feature: String,
    /// Curved stairs: turn to the left (anticlockwise) as they climb, instead of to the right.
    #[serde(default, skip_serializing_if = "is_false")]
    pub turn_left: bool,
    /// Stairs: the riser height asked for (0 = the height shared out between the treads).
    /// The number of treads follows the height.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub riser: f32,
    /// Stairs: the tread depth asked for, on the walking line (0 = from the size).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tread: f32,
    /// Stairs: which sides have railings.
    #[serde(default)]
    pub rail_side: RailSide,
    #[serde(default)]
    pub rail_style: RailStyle,
    /// Height of the handrail above the treads.
    #[serde(default = "rail_usual")]
    pub rail_h: f32,
    /// Gap between balusters, centre to centre.
    #[serde(default = "gap_usual")]
    pub baluster_gap: f32,
    /// Newel posts at the bottom and top.
    #[serde(default = "yes")]
    pub newels: bool,
    /// Flats: where they are hinged.
    #[serde(default)]
    pub hinge: HingeEdge,
    /// Flats: how far they stand open, degrees (below 0 = the usual for the kind).
    #[serde(default = "usual_swing")]
    pub swing_deg: f32,
    /// Flats: swing in (to the back) instead of out (to the audience).
    #[serde(default, skip_serializing_if = "is_false")]
    pub swing_in: bool,
    /// Wallpaper and plants.
    #[serde(default, skip_serializing_if = "Dressing::is_bare")]
    pub dressing: Dressing,
    /// Grand pianos: a bench at the keys.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bench: bool,
}

fn is_zero(x: &f32) -> bool {
    *x == 0.0
}
fn rail_usual() -> f32 {
    0.9
}
fn gap_usual() -> f32 {
    0.12
}
fn yes() -> bool {
    true
}
fn usual_swing() -> f32 {
    -1.0
}

fn usual() -> f32 {
    1.0
}

impl Unit {
    pub fn new(base: Base) -> Unit {
        let (w, d, h) = default_size(base);
        Unit {
            base,
            label: base.label().to_string(),
            w,
            d,
            h,
            count: 1,
            hollow: false,
            wall_t: 0.05,
            open: Vec::new(),
            openings: Vec::new(),
            roof: None,
            bevel: 0.0,
            treads: match base {
                Base::Stairs => 4,
                Base::CurvedStairs => 6,
                Base::SpiralStairs => 14,
                _ => 0,
            },
            finish: default_finish(base),
            place: Place::Beside,
            style: Style::of(base).first().copied().unwrap_or_default(),
            arc: match base {
                // These only bend if asked to.
                Base::Cyc | Base::Backdrop | Base::Counter | Base::Truss => 0.0,
                b => b.usual_arc(),
            },
            convex: false,
            density: 1.0,
            pleats: 1.0,
            opacity: 1.0,
            hang: match base {
                Base::Border => 3.8,
                Base::Batten | Base::Truss => 4.0,
                Base::HangingFoliage => 2.6,
                Base::Beam => 2.5,
                _ => 0.0,
            },
            rail: base == Base::SpiralStairs,
            cornice: false,
            dado: false,
            seed: 0,
            feature: String::new(),
            turn_left: false,
            riser: 0.0,
            tread: 0.0,
            rail_side: RailSide::Both,
            rail_style: RailStyle::Modern,
            rail_h: 0.9,
            baluster_gap: 0.12,
            newels: true,
            hinge: HingeEdge::None,
            swing_deg: -1.0,
            swing_in: false,
            dressing: Dressing::default(),
            bench: base == Base::Piano,
        }
    }
    /// How far its flats stand open, degrees.
    pub fn swing(&self) -> f32 {
        if self.swing_deg >= 0.0 {
            self.swing_deg
        } else if self.hinge == HingeEdge::Centre {
            76.0
        } else {
            0.0
        }
    }
    /// The hinge it really has: a book flat folds down the middle.
    pub fn hinged(&self) -> HingeEdge {
        if self.hinge == HingeEdge::None && self.base == Base::Wall && self.style == Style::BookFlat {
            HingeEdge::Centre
        } else if self.base == Base::Wall {
            self.hinge
        } else {
            HingeEdge::None
        }
    }
    /// Riser height of its stairs.
    pub fn riser_now(&self) -> f32 {
        self.h / self.treads.max(1) as f32
    }
    /// Tread depth of its stairs, on the walking line (the middle of the width).
    pub fn tread_now(&self) -> f32 {
        let n = self.treads.max(1) as f32;
        match self.base {
            Base::CurvedStairs => (self.d - self.w * 0.5).max(0.05) * self.arc.max(1.0).to_radians() / n,
            Base::SpiralStairs => self.w * 0.3 * self.arc.max(1.0).to_radians() / n,
            _ => self.d / n,
        }
    }
    /// Inside radius of curved stairs.
    pub fn inner_radius(&self) -> f32 {
        (self.d - self.w).max(0.0)
    }
    /// A thing from the lexicon at its usual size.
    pub fn of_term(term: usize) -> Unit {
        let mut r = Recipe { prompt: String::new(), name: String::new(), units: vec![crate::shape::make_unit(&crate::draft::DUnit::new(term), &mut Vec::new()).0], spot: None, mirror: [false; 3] };
        r.fit();
        r.units.remove(0)
    }
    /// Stairs that turn left or right as they climb.
    pub fn has_turn(&self) -> bool {
        matches!(self.base, Base::CurvedStairs | Base::SpiralStairs) || crate::build::natural_turn_left(&self.feature).is_some()
    }
    /// Has a number of treads that can be changed.
    pub fn has_treads(&self) -> bool {
        self.base == Base::Stairs || self.base.leads_round() || crate::scenic::has_treads(&self.feature)
    }
    /// Its entry in the lexicon, for named architecture.
    fn named(&self) -> Option<&'static crate::lexicon::Term> {
        crate::lexicon::find(&self.feature).map(|i| &crate::lexicon::TERMS[i])
    }
    /// Make it another variety, with that variety's usual colour and see-through-ness.
    pub fn restyle(&mut self, s: Style) {
        let was = crate::lexicon::TERMS.iter().find(|t| t.base == self.base && t.style == self.style);
        let t = crate::lexicon::TERMS.iter().find(|t| t.base == self.base && t.style == s);
        let colour = |t: Option<&crate::lexicon::Term>| t.and_then(|t| t.finish).map(|(kind, color)| Finish { kind, color }).unwrap_or(default_finish(self.base));
        if self.finish == colour(was) {
            self.finish = colour(t);
        }
        if was.map(|t| t.label == self.label).unwrap_or(false) {
            if let Some(t) = t {
                self.label = t.label.into();
            }
        }
        self.opacity = match (s, self.style) {
            (Style::Scrim, _) => 0.35,
            (_, Style::Scrim) => 1.0,
            _ => self.opacity,
        };
        self.style = s;
    }
    /// Where it goes when it's added to something else.
    pub fn usual_place(&self, main: Base) -> Place {
        if let Some(p) = self.named().and_then(|t| t.place) {
            return p;
        }
        match self.base {
            Base::Stairs | Base::Ramp | Base::CurvedStairs | Base::Vine | Base::HangingFoliage => Place::Front,
            Base::CurvedWall if self.style == Style::Bay => Place::Front,
            Base::Dome | Base::Rail | Base::Beam => Place::OnTop,
            b if b.tag() == Tag::SoftGoods && matches!(main, Base::Arch | Base::Frame | Base::Platform) => Place::Back,
            _ => Place::Beside,
        }
    }
    /// Is it built as separate walls (hollow, cut into, or with a side left out)?
    pub fn is_shell(&self) -> bool {
        self.base == Base::Box && (self.hollow || !self.openings.is_empty() || !self.open.is_empty())
    }
    /// Length of the wall on a side.
    pub fn face_len(&self, f: Face) -> f32 {
        match f {
            Face::Left | Face::Right => self.d,
            _ if self.base == Base::CurvedWall => self.run(),
            _ => self.w,
        }
    }
    /// How long a curved wall is, measured round the bend.
    pub fn run(&self) -> f32 {
        (radius(self.w, self.arc) - self.d * 0.5) * self.arc.to_radians()
    }
    /// The outside radius of its curve.
    pub fn bend_radius(&self) -> f32 {
        match self.base {
            Base::CurvedStairs => self.d,
            _ => radius(self.w, self.arc.max(1.0)),
        }
    }
    /// Bend it to this radius, keeping it as far round.
    pub fn set_bend_radius(&mut self, r: f32) {
        if self.base == Base::CurvedStairs {
            self.d = r;
        } else {
            self.w = 2.0 * r * arc_box(0.0, self.arc).0;
        }
    }
    /// Put several doors and windows on one wall side by side, doors in the middle.
    pub fn spread_openings(&mut self, face: Face) {
        let len = self.face_len(face);
        let mut idx: Vec<usize> = (0..self.openings.len()).filter(|i| self.openings[*i].face == face).collect();
        if idx.len() < 2 {
            return;
        }
        // Doors first, so they end up in the middle; the rest go either side in turn.
        idx.sort_by_key(|i| if matches!(self.openings[*i].kind, OpeningKind::Door | OpeningKind::Doorway | OpeningKind::Curtain) { 0 } else { 1 });
        let mut row: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
        for (k, i) in idx.iter().enumerate() {
            if k % 2 == 1 {
                row.push_front(*i);
            } else {
                row.push_back(*i);
            }
        }
        let gap_min = 0.12;
        let total: f32 = row.iter().map(|i| self.openings[*i].w).sum();
        let room = len - gap_min * (row.len() + 1) as f32;
        let k = if total > room && room > 0.1 { room / total } else { 1.0 };
        let gap = ((len - total * k) / (row.len() + 1) as f32).max(0.02);
        let mut x = -len * 0.5 + gap;
        for i in row {
            let o = &mut self.openings[i];
            o.w *= k;
            o.x = x + o.w * 0.5;
            x += o.w + gap;
        }
    }
}

/// Everything needed to build one object again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    /// The words it was made from.
    pub prompt: String,
    pub name: String,
    pub units: Vec<Unit>,
    /// Where on the stage it was asked for: left/right (+ = stage left) and down/upstage
    /// (+ = downstage).
    #[serde(default)]
    pub spot: Option<(i8, i8)>,
    /// Mirrored left to right, upside down, front to back (x, y, z). Left/right and front/back
    /// are built into the blocks; upside down is done by Stagecraft when it draws the piece.
    #[serde(default, skip_serializing_if = "no_mirror")]
    pub mirror: [bool; 3],
}

fn no_mirror(m: &[bool; 3]) -> bool {
    !m.iter().any(|x| *x)
}

/// One line of the tool-steps preview.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolStep {
    pub tool: &'static str,
    pub text: String,
}

impl Recipe {
    /// Keep everything buildable: sizes in range, doors and windows inside their walls.
    /// Returns what had to be changed, in plain words.
    pub fn fit(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        let ok = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.max(lo).min(hi.max(lo)) } else { lo };
        for u in self.units.iter_mut() {
            for (name, v) in [("wide", &mut u.w), ("deep", &mut u.d), ("high", &mut u.h)] {
                let lo = if name == "deep" { 0.01 } else { MIN_SIZE };
                let n = ok(*v, lo, MAX_SIZE);
                if (n - *v).abs() > 1e-4 || !v.is_finite() {
                    notes.push(format!("{} made {n:.2} m {name} (sizes go from {lo:.2} m to {MAX_SIZE:.0} m)", u.label));
                }
                *v = n;
            }
            u.count = u.count.clamp(1, 24);
            u.treads = if u.has_treads() { u.treads.clamp(1, 60) } else { 0 };
            u.arc = match u.base {
                Base::SpiralStairs => ok(u.arc, 60.0, 1080.0),
                Base::CurvedWall | Base::CurvedPlatform | Base::SCurve | Base::CurvedStairs => ok(u.arc, 10.0, 360.0),
                b if b.bends() => ok(u.arc, 0.0, 360.0),
                _ => ok(u.arc, 0.0, 360.0),
            };
            if u.base.is_round() && u.base != Base::Tree {
                u.d = u.w;
            }
            // Stairs built to a riser and tread size: the count follows the height, the
            // depth (or the radius of a curve) follows the treads.
            u.riser = if u.riser > 0.0 { ok(u.riser, 0.05, 0.4) } else { 0.0 };
            u.tread = if u.tread > 0.0 { ok(u.tread, 0.1, 1.0) } else { 0.0 };
            if matches!(u.base, Base::Stairs | Base::CurvedStairs | Base::SpiralStairs) {
                if u.riser > 0.0 {
                    u.treads = ((u.h / u.riser).round() as u32).clamp(1, 60);
                }
                if u.tread > 0.0 {
                    let n = u.treads.max(1) as f32;
                    match u.base {
                        Base::Stairs => u.d = ok(n * u.tread, 0.1, MAX_SIZE),
                        Base::CurvedStairs => u.d = ok(n * u.tread / u.arc.max(10.0).to_radians() + u.w * 0.5, 0.2, MAX_SIZE),
                        _ => {}
                    }
                }
            }
            if u.base == Base::CurvedStairs {
                u.d = u.d.max(u.w + 0.3);
            }
            u.rail_h = ok(u.rail_h, 0.5, 1.5);
            u.baluster_gap = ok(u.baluster_gap, 0.08, 2.0);
            u.swing_deg = if u.swing_deg < 0.0 { -1.0 } else { ok(u.swing_deg, 0.0, 180.0) };
            u.dressing.scale = ok(u.dressing.scale, 0.25, 4.0);
            u.seed &= 0xF_FFFF;
            u.density = ok(u.density, 0.15, 3.0);
            u.pleats = ok(u.pleats, 0.0, 3.0);
            u.opacity = ok(u.opacity, 0.08, 1.0);
            u.hang = ok(u.hang, 0.0, 20.0);
            u.wall_t = ok(u.wall_t, 0.01, u.w.min(u.d) * 0.3);
            u.bevel = ok(u.bevel, 0.0, u.w.min(u.d).min(u.h) * 0.45);
            let mut seen = Vec::new();
            u.open.retain(|f| {
                let new = !seen.contains(f);
                seen.push(*f);
                new
            });
            if u.roof.is_some() && (!u.base.takes_roof() || (u.base == Base::CurvedWall && u.arc < 300.0)) {
                notes.push(format!("A roof needs walls or a column under it, so it was left off the {}", u.label.to_lowercase()));
                u.roof = None;
            }
            if let Some(r) = u.roof.as_mut() {
                r.pitch = ok(r.pitch, 0.0, 75.0);
                r.overhang = ok(r.overhang, 0.0, 2.0);
                r.thick = ok(r.thick, 0.01, 0.5);
            }
            if !u.base.has_walls() && !u.openings.is_empty() {
                notes.push(format!("Doors and windows need a box or a wall, so they were left off the {}", u.label.to_lowercase()));
                u.openings.clear();
            }
            let (w, d, h, t) = (u.face_len(Face::Front), u.d, u.h, u.wall_t);
            let wall = u.base.is_wall();
            for o in u.openings.iter_mut() {
                if wall && o.face != Face::Front {
                    // A flat wall has one face to cut.
                    o.face = Face::Front;
                }
                let len = match o.face {
                    Face::Left | Face::Right => d,
                    _ => w,
                };
                let edge = if wall { 0.04 } else { t.max(0.04) }.min(len * 0.2);
                let max_w = len - 2.0 * edge;
                if o.kind == OpeningKind::FlatDoors {
                    // Hinged on the jambs, the whole height of the side.
                    (o.w, o.h, o.sill, o.x, o.arched, o.frame, o.double) = (max_w.max(0.02), h, 0.0, 0.0, false, false, true);
                    o.split = ok(o.split, 0.1, 0.9);
                    o.open_deg = ok(o.open_deg, 0.0, 180.0);
                    o.open_right = o.open_right.map(|r| ok(r, 0.0, 180.0));
                    continue;
                }
                if o.w > max_w + 1e-3 {
                    notes.push(format!("{} made {max_w:.2} m wide to fit the wall", o.label()));
                }
                o.w = ok(o.w, 0.02, max_w);
                // Something has to be left over the top of it.
                let top = h - 0.04f32.min(h * 0.1);
                if o.h > top + 1e-3 {
                    notes.push(format!("{} made {top:.2} m high to fit the wall", o.label()));
                }
                o.h = ok(o.h, 0.02, top);
                o.sill = ok(o.sill, 0.0, top - o.h);
                let room = ((len - o.w) * 0.5 - edge).max(0.0);
                o.x = if o.x.is_finite() { o.x.clamp(-room, room) } else { 0.0 };
                o.open_deg = ok(o.open_deg, 0.0, 110.0);
                o.open_right = o.open_right.map(|r| ok(r, 0.0, 110.0));
                o.split = ok(o.split, 0.1, 0.9);
                o.reveal = ok(o.reveal, 0.0, 1.5);
                if o.kind == OpeningKind::Rose {
                    // Round windows are as tall as they are wide.
                    o.h = o.h.min(o.w);
                    o.w = o.h;
                }
            }
        }
        notes
    }

    /// The tool operations that build this object, in order and in plain words.
    /// `len` writes a length the way the person likes it (metres or feet).
    pub fn tool_steps(&self, len: &dyn Fn(f32) -> String) -> Vec<ToolStep> {
        let mut v: Vec<ToolStep> = Vec::new();
        let mut add = |tool: &'static str, text: String| v.push(ToolStep { tool, text });
        for (i, u) in self.units.iter().enumerate() {
            let times = if u.count > 1 { format!(" × {}", u.count) } else { String::new() };
            match u.base {
                Base::Stairs => add("Stairs", format!("{}{times}: {} wide, {} deep, {} high, {} treads", u.label, len(u.w), len(u.d), len(u.h), u.treads)),
                Base::Ramp => add("Ramp", format!("{}{times}: {} wide, {} long, rising {}", u.label, len(u.w), len(u.d), len(u.h))),
                b @ (Base::Cylinder | Base::Cone | Base::Sphere | Base::Column | Base::Disc) if b.is_round() => add("Cylinder", format!("{}{times}: {} across, {} high", u.label, len(u.w), len(u.h))),
                Base::Wall | Base::Arch | Base::Frame => add("Box", format!("{}{times}: {} wide, {} high, {} thick", u.label, len(u.w), len(u.h), len(u.d))),
                Base::Box | Base::Platform | Base::Table | Base::Crate => {
                    add("Box", format!("{}{times}: draw a {} × {} outline on the floor", u.label, len(u.w), len(u.d)));
                    add("Push-pull", format!("pull it up to {}", len(u.h)));
                }
                b => {
                    let size = if b.is_thin() { format!("{} wide, {} high", len(u.w), len(u.h)) } else { format!("{} wide, {} deep, {} high", len(u.w), len(u.d), len(u.h)) };
                    let tool = match b.tag() {
                        Tag::Nature if matches!(b, Base::Rock | Base::Cliff) => "Rock",
                        Tag::Nature => "Grow",
                        Tag::SoftGoods => "Hang",
                        Tag::Furniture => "Furniture",
                        Tag::Curved => "Curve",
                        _ => "Box",
                    };
                    let style = if u.style == Style::Plain { String::new() } else { format!(" ({})", u.style.label().to_lowercase()) };
                    add(tool, format!("{}{style}{times}: {size}", u.label));
                    if b.leads_round() {
                        add("Stairs", format!("{} treads{}", u.treads, if u.rail { ", with a handrail" } else { "" }));
                    }
                }
            }
            if u.base.bends() && u.arc > 0.5 {
                add("Bend", format!("bend it round {:.0}°, radius {}{}", u.arc, len(u.bend_radius()), if u.convex { ", bulging to the audience" } else { "" }));
            }
            if u.base == Base::Stairs && u.rail {
                add("Rail", "add a handrail each side".into());
            }
            if matches!(u.base, Base::Curtain | Base::Border) && u.pleats > 0.05 {
                add("Pleat", format!("gather it into folds, {:.0}% full", u.pleats * 100.0));
            }
            if u.base.tag() == Tag::SoftGoods && u.opacity < 0.99 {
                add("Gauze", format!("make it see-through, {:.0}% solid", u.opacity * 100.0));
            }
            if u.base.tag() == Tag::Nature && !matches!(u.base, Base::Rock | Base::Cliff | Base::Stump | Base::Log) && (u.density - 1.0).abs() > 0.01 {
                add("Leaves", format!("{:.0}% as leafy as usual", u.density * 100.0));
            }
            if u.dado {
                add("Trim", "panel the lower part of the walls".into());
            }
            if u.cornice {
                add("Trim", "run a cornice along the top".into());
            }
            if u.is_shell() {
                add("Shell", format!("hollow it out with walls {} thick", len(u.wall_t)));
            }
            for f in &u.open {
                add("Cut", format!("leave the {} open", f.label()));
            }
            if u.base == Base::Arch {
                add("Cut", "cut the arch through it".into());
            }
            for o in &u.openings {
                let side = if o.x.abs() < 0.01 { " in the middle of".to_string() } else { format!(", {} {} of the middle of", len(o.x.abs()), if o.x > 0.0 { "right" } else { "left" }) };
                let sill = if o.sill > 0.01 { format!(", {} off the floor", len(o.sill)) } else { String::new() };
                add("Cut", format!("{}: cut {} × {}{side} the {}{sill}", o.label(), len(o.w), len(o.h), o.face.label()));
                let frame = if o.frame { ", with a frame" } else { "" };
                match o.kind {
                    OpeningKind::Door => add("Door", format!("hang {}{frame}", if o.double { "two doors on hinges" } else { "a door on hinges" })),
                    OpeningKind::Window | OpeningKind::Rose => add("Window", format!("fit glass and glazing bars{frame}")),
                    OpeningKind::Curtain => add("Drape", "hang a curtain in it".into()),
                    _ if o.frame => add("Door", "put a frame round it".into()),
                    _ => {}
                }
            }
            if u.bevel > 0.0 {
                add("Bevel", format!("bevel the top edge by {}", len(u.bevel)));
            }
            if let Some(r) = &u.roof {
                let detail = match r.kind {
                    RoofKind::Flat => String::new(),
                    RoofKind::Gable => format!(", pitch {:.0}°, triangle facing the {}", r.pitch, if r.ridge_across { "sides" } else { "front" }),
                    _ => format!(", pitch {:.0}°", r.pitch),
                };
                add("Roof", format!("{}{detail}, overhanging {}", r.kind.label(), len(r.overhang)));
            }
            add("Paint", format!("{}: {}", u.label, u.finish.kind.label().to_lowercase()));
            if i > 0 {
                add("Move", format!("put the {} {}", u.label.to_lowercase(), u.place.label()));
            }
        }
        match self.units.first().map(|u| u.hang).unwrap_or(0.0) {
            h if h > 0.01 => add("Hang", format!("hang it with its bottom edge {} off the stage", len(h))),
            _ => add("Snap", "stand it on the stage floor, front to the audience".into()),
        }
        v
    }

    /// Where it belongs in the library.
    pub fn tag(&self) -> Tag {
        match self.units.first() {
            // A wagon of scenery is a level; a bent truss or bar is a curve.
            Some(u) if u.arc > 0.5 && !matches!(u.base.tag(), Tag::SoftGoods | Tag::Furniture) => Tag::Curved,
            Some(u) => u.base.tag(),
            None => Tag::Architecture,
        }
    }

    /// How far off the stage its bottom edge hangs.
    pub fn hang(&self) -> f32 {
        self.units.first().map(|u| u.hang).unwrap_or(0.0)
    }

    /// A short name made from the parts ("House with door and gable roof").
    pub fn auto_name(&self) -> String {
        let Some(u) = self.units.first() else { return "Object".into() };
        let mut name = if u.count > 1 { format!("{} {}s", u.count, u.label.trim_end_matches('s')) } else { u.label.clone() };
        let mut bits: Vec<(String, usize)> = Vec::new();
        let mut note = |l: String, n: usize| match bits.iter_mut().find(|b| b.0 == l) {
            Some(b) => b.1 += n,
            None => bits.push((l, n)),
        };
        for o in &u.openings {
            note(o.label().to_lowercase(), 1);
        }
        if let Some(r) = &u.roof {
            note(if r.kind == RoofKind::Gable { "gable roof".into() } else { r.kind.label().to_lowercase() }, 1);
        }
        for x in self.units.iter().skip(1) {
            note(x.label.to_lowercase(), x.count.max(1) as usize);
        }
        let words: Vec<String> = bits.into_iter().take(3).map(|(l, n)| if n > 1 && !l.ends_with('s') { format!("{n} {l}s") } else { l }).collect();
        if let Some((last, rest)) = words.split_last() {
            name += " with ";
            name += &if rest.is_empty() { last.clone() } else { format!("{} and {last}", rest.join(", ")) };
        }
        name
    }
}
