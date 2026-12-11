// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Compound structures: one scenic unit with walls, doors, a porch, wheels, a roof that can be
//! swapped, and joints that open, slide and move on cues. This file is the saved data; the
//! blocks it makes are in `structbuild.rs`.

use serde::{Deserialize, Serialize};

/// Unique identifiers for structures, sub-parts, cues, and rigging/audio links.
pub type StructureId = String;
pub type PartId = String;
pub type JointId = String;
/// A show-control cue's number in the workspace, as text.
pub type CueId = String;

/// A single compound scenic unit placed on the stage (e.g. a 2m x 1.5m x 2m box
/// with a porch, columns, hinged flats, caster base, and interchangeable roof).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageObject {
    pub id: StructureId,
    pub name: String,
    #[serde(default)]
    pub kind: ObjectKind,
    /// Base footprint and height in metres (width = X, height = Y, depth = Z).
    pub dimensions: Dimensions3D,
    /// Root stage transform (position, rotation in degrees, and optional caster truck state).
    pub transform: StageTransform,
    /// Optional wheeled/caster base enabling stage travel and brake locking.
    pub caster_base: Option<CasterBase>,
    /// Optional porch extension attached to a chosen side of the main body.
    pub porch: Option<PorchSpec>,
    /// What each wall is, where it isn't a plain flat. Change with `swap_wall`.
    #[serde(default)]
    pub walls: Vec<Wall>,
    /// Colours, materials and patterns of its faces.
    #[serde(default)]
    pub surfaces: SurfaceMap,
    /// Solid walls, doors, windows, hinged flats, and scenic/practical attachments.
    pub parts: Vec<ScenicPart>,
    /// Functional degrees of freedom (hinges, drawers, sliders, caster travel).
    pub joints: Vec<ArticulatedJoint>,
    /// Active or suggested roof configuration that can be hot-swapped in place.
    pub roof: RoofSpec,
}

/// What sort of thing a stage object is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectKind {
    #[default]
    Compound,
    Furniture,
    SetDressing,
    HandAndPractical,
    Scenery,
}

/// What fills one side of a stage object.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum WallSlot {
    SolidFlat,
    HingedFlats { panel_count: u8, width_m: Option<f32>, height_m: Option<f32>, hinge_edge: HingeEdge, max_swing_deg: f32 },
    Doorway { width_m: f32, height_m: f32 },
    Window { width_m: f32, height_m: f32, sliding: bool },
    ArchOpening { width_m: f32, height_m: f32 },
    OpenSide,
}

/// Which edge hinged flats swing from, seen from outside. `Both` = half from each end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HingeEdge {
    Left,
    Right,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Wall {
    pub side: CardinalSide,
    pub slot: WallSlot,
}

/// The finish of everything (None = the piece's own colour), and of sides that differ. Parts
/// have their own in `ScenicPart::surface`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SurfaceMap {
    pub default: Option<SurfaceStyle>,
    pub sides: Vec<(CardinalSide, SurfaceStyle)>,
}

impl SurfaceMap {
    pub fn side(&self, s: CardinalSide) -> Option<&SurfaceStyle> {
        self.sides.iter().find(|x| x.0 == s).map(|x| &x.1)
    }
    pub fn set_side(&mut self, s: CardinalSide, f: Option<SurfaceStyle>) {
        self.sides.retain(|x| x.0 != s);
        if let Some(f) = f {
            self.sides.push((s, f));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Dimensions3D {
    pub width_m: f32,
    pub height_m: f32,
    pub depth_m: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StageTransform {
    pub position_m: Vec3,
    pub rotation_deg: Vec3,
    pub scale: Vec3,
}

/// Caster wheels / scenic truck behaviour for rolling set pieces on stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CasterBase {
    pub enabled: bool,
    pub wheel_count: u8,
    pub wheel_radius_m: f32,
    pub brakes_locked: bool,
    /// Optional floor track / guide constraint if the unit rolls along a set path.
    pub travel_bounds: Option<FloorBounds>,
}

/// Stage positions: x across (+ = stage left), z towards the audience (upstage is negative).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FloorBounds {
    pub min_x_m: f32,
    pub max_x_m: f32,
    pub min_z_m: f32,
    pub max_z_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardinalSide {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
}

impl CardinalSide {
    pub const WALLS: [CardinalSide; 4] = [CardinalSide::Front, CardinalSide::Back, CardinalSide::Left, CardinalSide::Right];
    pub fn label(self) -> &'static str {
        match self {
            CardinalSide::Front => "front",
            CardinalSide::Back => "back",
            CardinalSide::Left => "left",
            CardinalSide::Right => "right",
            CardinalSide::Top => "top",
            CardinalSide::Bottom => "bottom",
        }
    }
}

/// Front/side porch with support posts/columns that can share or extend the roof.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PorchSpec {
    pub side: CardinalSide,
    pub depth_m: f32,
    pub width_m: Option<f32>,
    pub column_count: u8,
    pub step_height_m: f32,
    pub include_in_roof_span: bool,
    /// A roof of its own, instead of a plain lean-to.
    #[serde(default)]
    pub roof: Option<RoofSpec>,
}

/// Individual sub-part inside a compound structure. On a side, `local_offset_m` is measured
/// from the middle of that wall's foot: along it, up, and outwards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScenicPart {
    pub id: PartId,
    pub label: String,
    pub side: Option<CardinalSide>,
    pub dimensions: Dimensions3D,
    pub local_offset_m: Vec3,
    pub kind: ScenicPartKind,
    pub surface: SurfaceStyle,
    /// References a joint in `StageObject::joints` if this part articulates.
    pub joint_id: Option<JointId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ScenicPartKind {
    WallFlat {
        is_hinged_flat: bool,
    },
    Door {
        swing_inward: bool,
        has_handle: bool,
    },
    Window {
        sliding: bool,
    },
    Drawer {
        front_panel_height_m: f32,
    },
    Column {
        profile: ColumnStyle,
    },
    PracticalLight {
        fixture_type: PracticalFixtureType,
        /// Optional link to a lighting plot patch/channel ID.
        lighting_patch_id: Option<String>,
        gel_code: Option<String>,
        intensity_pct: f32,
    },
    /// A ready-made part from the Build Custom Piece catalogue, by name ("chimney").
    CustomMeshRef {
        asset_key: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnStyle {
    SquarePost,
    TurnedBaluster,
    ClassicalFluted,
}

impl ColumnStyle {
    pub const ALL: [(ColumnStyle, &'static str); 3] = [(ColumnStyle::SquarePost, "Square post"), (ColumnStyle::TurnedBaluster, "Turned post"), (ColumnStyle::ClassicalFluted, "Fluted column")];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PracticalFixtureType {
    Chandelier,
    WallSconce,
    TableLamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurfaceStyle {
    pub material_preset: String,
    pub colour_hex: String,
    pub roughness: f32,
    #[serde(default)]
    pub metallic: f32,
    #[serde(default)]
    pub texture_pattern: crate::model::TexturePattern,
}

impl SurfaceStyle {
    pub fn new(m: crate::model::Material, rgb: [u8; 3]) -> SurfaceStyle {
        let mut s = SurfaceStyle { material_preset: m.label().into(), colour_hex: String::new(), roughness: 0.7, metallic: if m == crate::model::Material::Metal { 0.8 } else { 0.0 }, texture_pattern: Default::default() };
        s.set_rgb(rgb);
        s
    }
    pub fn rgb(&self) -> [u8; 3] {
        let h = self.colour_hex.trim_start_matches('#');
        let at = |i: usize| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok());
        match (at(0), at(2), at(4)) {
            (Some(r), Some(g), Some(b)) => [r, g, b],
            _ => [160, 140, 110],
        }
    }
    pub fn set_rgb(&mut self, c: [u8; 3]) {
        self.colour_hex = format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    }
    /// How much it shines, from how rough and how metallic it is.
    pub fn shine(&self) -> f32 {
        ((1.0 - self.roughness).clamp(0.0, 1.0) * 0.35 + self.metallic.clamp(0.0, 1.0) * 0.45).min(0.8)
    }
    /// Finish a block this way.
    pub fn paint(&self, p: &mut crate::model::Part) {
        (p.color, p.material, p.pattern) = (Some(self.rgb()), Some(self.material()), self.texture_pattern);
        // The usual roughness leaves each material its usual shine.
        if (self.roughness - 0.7).abs() > 0.01 || (self.metallic > 0.0 && self.material() != crate::model::Material::Metal) {
            p.shine = Some(self.shine());
        }
    }
    pub fn material(&self) -> crate::model::Material {
        use crate::model::Material;
        let p = self.material_preset.to_lowercase();
        Material::ALL.into_iter().find(|m| m.label().to_lowercase() == p || (!p.is_empty() && m.label().to_lowercase().contains(&p))).unwrap_or(Material::PaintedWood)
    }
}

/// Roof configuration with hot-swappable styles and system suggestions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoofSpec {
    pub active_style: RoofStyle,
    pub pitch_deg: f32,
    pub overhang_m: f32,
    pub ridge_along_width: bool,
    pub cladding: SurfaceStyle,
    /// Suggested roof styles ranked/generated from structure dimensions & prompt context.
    pub suggested_styles: Vec<RoofSuggestion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoofSuggestion {
    pub style: RoofStyle,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoofStyle {
    FlatDeck { walkable: bool, parapet: bool },
    SingleSlopeSkillion,
    GablePitched,
    HipOrPyramid,
    GambrelBarn,
    Mansard,
    ArchedBarrelVault,
    CurvedPagoda,
    OpenTrussPergola,
}

impl RoofStyle {
    pub const ALL: [RoofStyle; 9] = [
        RoofStyle::GablePitched,
        RoofStyle::HipOrPyramid,
        RoofStyle::SingleSlopeSkillion,
        RoofStyle::FlatDeck { walkable: true, parapet: true },
        RoofStyle::GambrelBarn,
        RoofStyle::Mansard,
        RoofStyle::ArchedBarrelVault,
        RoofStyle::CurvedPagoda,
        RoofStyle::OpenTrussPergola,
    ];
    pub fn label(self) -> &'static str {
        match self {
            RoofStyle::FlatDeck { .. } => "Flat deck",
            RoofStyle::SingleSlopeSkillion => "Single slope (skillion)",
            RoofStyle::GablePitched => "House roof (gable)",
            RoofStyle::HipOrPyramid => "Hip / pyramid",
            RoofStyle::GambrelBarn => "Barn (gambrel)",
            RoofStyle::Mansard => "Mansard",
            RoofStyle::ArchedBarrelVault => "Arched (barrel vault)",
            RoofStyle::CurvedPagoda => "Pagoda",
            RoofStyle::OpenTrussPergola => "Open beams (pergola)",
        }
    }
    /// The same kind of roof, whatever its settings.
    pub fn same_kind(self, o: RoofStyle) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&o)
    }
    /// A steepness that suits it.
    pub fn usual_pitch(self) -> f32 {
        match self {
            RoofStyle::FlatDeck { .. } | RoofStyle::OpenTrussPergola => 0.0,
            RoofStyle::SingleSlopeSkillion => 12.0,
            RoofStyle::HipOrPyramid => 32.0,
            RoofStyle::Mansard => 60.0,
            RoofStyle::GambrelBarn => 45.0,
            RoofStyle::ArchedBarrelVault => 40.0,
            RoofStyle::GablePitched | RoofStyle::CurvedPagoda => 38.0,
        }
    }
}

/// Functional joints that can be manipulated directly or animated across cues.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArticulatedJoint {
    pub id: JointId,
    pub label: String,
    pub motion: JointMotion,
    /// Current normalized or physical value (angle in degrees for Hinge; extension in metres for Slide).
    pub current_value: f32,
    /// Default rest state (e.g. `0.0` closed).
    pub closed_value: f32,
    /// Maximum open/extended state (e.g. `90.0` deg or `0.45` m).
    pub open_value: f32,
}

impl ArticulatedJoint {
    /// The smallest and largest value it can have.
    pub fn range(&self) -> (f32, f32) {
        let (a, b) = match self.motion {
            JointMotion::Hinge { min_deg, max_deg, .. } => (min_deg, max_deg),
            JointMotion::LinearSlide { min_travel_m, max_travel_m, .. } => (min_travel_m, max_travel_m),
        };
        (a.min(b), b.max(a))
    }
    pub fn set(&mut self, v: f32) {
        let (a, b) = self.range();
        self.current_value = if v.is_finite() { v.clamp(a, b) } else { self.closed_value };
    }
    pub fn is_open(&self) -> bool {
        (self.current_value - self.closed_value).abs() > 1e-3
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JointMotion {
    Hinge {
        pivot_local_m: Vec3,
        axis: Vec3,
        min_deg: f32,
        max_deg: f32,
    },
    LinearSlide {
        axis: Vec3,
        min_travel_m: f32,
        max_travel_m: f32,
    },
}

/// Keyframe target linking a structure or joint to a lighting/sound cue state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructureCueState {
    pub cue_id: CueId,
    pub structure_id: StructureId,
    /// Where the middle of its body goes.
    pub position_m: Option<Vec3>,
    pub rotation_y_deg: Option<f32>,
    /// The brakes after the move. `Some` takes them off for the move; with `None` a unit whose
    /// brakes are on stays where it is.
    pub brakes_locked: Option<bool>,
    pub joint_targets: Vec<JointTarget>,
    pub transition_sec: f32,
}

// Not `Copy`: the joint's name is a String.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JointTarget {
    pub joint_id: JointId,
    pub target_value: f32,
}

impl StageObject {
    pub fn brakes_on(&self) -> bool {
        self.caster_base.as_ref().map(|c| c.enabled && c.brakes_locked).unwrap_or(false)
    }
    pub fn joint_mut(&mut self, id: &str) -> Option<&mut ArticulatedJoint> {
        self.joints.iter_mut().find(|j| j.id == id)
    }
    pub fn is_open(&self) -> bool {
        self.joints.iter().any(|j| j.is_open())
    }
    /// Open everything, or shut it all if anything is open.
    pub fn toggle_open(&mut self) {
        let shut = self.is_open();
        for j in &mut self.joints {
            let v = if shut { j.closed_value } else { j.open_value };
            j.set(v);
        }
    }

    /// Roofs that would suit it, best first, with the reason in plain words.
    pub fn suggest_roofs(&self) -> Vec<RoofSuggestion> {
        use RoofStyle::*;
        let Dimensions3D { width_m: w, height_m: h, depth_m: d } = self.dimensions;
        let words = self.name.to_lowercase();
        let has = |l: &[&str]| l.iter().any(|x| words.contains(x));
        let mut v: Vec<(i32, RoofStyle, &str)> = Vec::new();
        let mut add = |n: i32, s: RoofStyle, r: &'static str| v.push((n, s, r));
        // What it's called.
        if has(&["barn", "farm", "stable"]) {
            add(100, GambrelBarn, "the usual roof for a barn");
        }
        if has(&["paris", "french", "hotel", "mansion"]) {
            add(100, Mansard, "looks like a Paris rooftop");
        }
        if has(&["pagoda", "japan", "china", "chinese", "temple", "mikado"]) {
            add(100, CurvedPagoda, "fits an East Asian setting");
        }
        if has(&["garden", "arbour", "arbor", "pergola", "market"]) {
            add(100, OpenTrussPergola, "open beams suit a garden");
        }
        if has(&["shed", "shack", "lean", "bus", "modern"]) {
            add(100, SingleSlopeSkillion, "simple, like a shed");
        }
        if has(&["castle", "tower", "roof", "juliet", "flat", "ship"]) {
            add(100, FlatDeck { walkable: true, parapet: true }, "actors can stand on top");
        }
        if has(&["wagon", "caravan", "train", "tunnel", "gypsy"]) {
            add(100, ArchedBarrelVault, "a rounded top, like a caravan");
        }
        // Its shape.
        let long = w.max(d) / w.min(d).max(0.1);
        if long < 1.25 {
            add(60, HipOrPyramid, "nearly square, so it comes to a neat point");
        }
        if long > 2.2 {
            add(62, ArchedBarrelVault, "long and narrow");
        }
        if h >= 1.8 {
            add(70, GablePitched, if self.porch.is_some() { "the classic house with a porch" } else { "reads as a house straight away" });
        }
        if h < 1.8 {
            add(65, FlatDeck { walkable: true, parapet: false }, "low enough to use as a platform");
        }
        if h > 2.6 {
            add(58, SingleSlopeSkillion, "keeps a tall unit under the lights");
        }
        if self.caster_base.as_ref().map(|c| c.enabled).unwrap_or(false) {
            add(50, FlatDeck { walkable: false, parapet: false }, "light and low, so it rolls easily");
        }
        add(40, SingleSlopeSkillion, "low and quick to build");
        add(30, GablePitched, "always works");
        add(20, HipOrPyramid, "looks good from every side");
        add(10, OpenTrussPergola, "lets light from above through");
        v.sort_by_key(|x| -x.0);
        let mut out: Vec<RoofSuggestion> = Vec::new();
        for (_, style, reason) in v {
            if !out.iter().any(|o| o.style.same_kind(style)) {
                out.push(RoofSuggestion { style, reason: reason.into() });
            }
        }
        out.truncate(4);
        out
    }
}

/// A part to add.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewPart {
    Door,
    Window,
    SlidingWindow,
    HingedFlat,
    Drawer,
    Column,
    Chandelier,
    Sconce,
    Lamp,
}

impl NewPart {
    pub const ALL: [(NewPart, &'static str); 9] = [
        (NewPart::Door, "🚪 Door"),
        (NewPart::Window, "Window"),
        (NewPart::SlidingWindow, "Sliding window"),
        (NewPart::HingedFlat, "Hinged wall"),
        (NewPart::Drawer, "Drawer"),
        (NewPart::Column, "Column"),
        (NewPart::Chandelier, "💡 Chandelier"),
        (NewPart::Sconce, "💡 Wall light"),
        (NewPart::Lamp, "💡 Lamp"),
    ];
}

impl StageObject {
    /// Add a part, with a joint if it opens. Returns its id.
    pub fn add(&mut self, what: NewPart, side: CardinalSide) -> PartId {
        use crate::model::Material as M;
        let n = (1..).find(|n| !self.parts.iter().any(|p| p.id == format!("part-{n}"))).unwrap_or(1);
        let id = format!("part-{n}");
        let Dimensions3D { width_m: w, height_m: h, depth_m: d } = self.dimensions;
        let len = if matches!(side, CardinalSide::Left | CardinalSide::Right) { d } else { w };
        let dims = |width_m, height_m, depth_m| Dimensions3D { width_m, height_m, depth_m };
        let at = |x, y, z| Vec3 { x, y, z };
        let wood = SurfaceStyle::new(M::Timber, [120, 70, 40]);
        let white = SurfaceStyle::new(M::PaintedWood, [235, 230, 220]);
        let brass = SurfaceStyle::new(M::Metal, [200, 170, 90]);
        let light = |fixture_type| ScenicPartKind::PracticalLight { fixture_type, lighting_patch_id: None, gel_code: None, intensity_pct: 80.0 };
        let (label, dm, off, kind, surface, joint) = match what {
            NewPart::Door => ("Door", dims(0.8f32.min(len * 0.7), 1.9f32.min(h * 0.9), 0.04), at(0.0, 0.0, 0.0), ScenicPartKind::Door { swing_inward: false, has_handle: true }, wood, true),
            NewPart::Window | NewPart::SlidingWindow => {
                let sliding = what == NewPart::SlidingWindow;
                (if sliding { "Sliding window" } else { "Window" }, dims(0.8f32.min(len * 0.6), h * 0.4, 0.04), at(0.0, h * 0.4, 0.0), ScenicPartKind::Window { sliding }, white, sliding)
            }
            NewPart::HingedFlat => ("Hinged wall", dims(len, h, 0.05), at(0.0, 0.0, 0.0), ScenicPartKind::WallFlat { is_hinged_flat: true }, SurfaceStyle::new(M::PaintedWood, [188, 172, 140]), true),
            NewPart::Drawer => ("Drawer", dims(0.7f32.min(len * 0.6), 0.25, 0.45f32.min(d.min(w) * 0.6)), at(0.0, 0.15, 0.0), ScenicPartKind::Drawer { front_panel_height_m: 0.25 }, wood, true),
            NewPart::Column => ("Column", dims(0.16, h, 0.16), at(-len * 0.5, 0.0, 0.12), ScenicPartKind::Column { profile: ColumnStyle::TurnedBaluster }, white, false),
            NewPart::Chandelier => ("Chandelier", dims(0.6, 0.4, 0.6), at(0.0, h - 0.6, 0.0), light(PracticalFixtureType::Chandelier), brass, false),
            NewPart::Sconce => ("Wall light", dims(0.14, 0.26, 0.14), at(len * 0.32, h * 0.7, 0.0), light(PracticalFixtureType::WallSconce), brass, false),
            NewPart::Lamp => ("Lamp", dims(0.3, 0.5, 0.3), at(0.0, 0.0, 0.3), light(PracticalFixtureType::TableLamp), brass, false),
        };
        let same = self.parts.iter().filter(|p| p.label.starts_with(label)).count();
        let label = if same > 0 { format!("{label} {}", same + 1) } else { label.to_string() };
        let joint_id = joint.then(|| format!("joint-{n}"));
        if let Some(j) = &joint_id {
            // Its motion is worked out from where the part is, in `refresh`.
            let (motion, open) = match kind {
                ScenicPartKind::Drawer { .. } | ScenicPartKind::Window { .. } => (JointMotion::LinearSlide { axis: at(0.0, 0.0, 1.0), min_travel_m: 0.0, max_travel_m: 0.4 }, 0.4),
                _ => (JointMotion::Hinge { pivot_local_m: at(0.0, 0.0, 0.0), axis: at(0.0, 1.0, 0.0), min_deg: 0.0, max_deg: 110.0 }, 90.0),
            };
            self.joints.push(ArticulatedJoint { id: j.clone(), label: label.clone(), motion, current_value: 0.0, closed_value: 0.0, open_value: open });
        }
        // A chandelier hangs in the middle; everything else goes on a side.
        let side = (what != NewPart::Chandelier).then_some(side);
        self.parts.push(ScenicPart { id: id.clone(), label, side, dimensions: dm, local_offset_m: off, kind, surface, joint_id });
        self.refresh();
        id
    }
    pub fn remove_part(&mut self, id: &str) {
        if let Some(i) = self.parts.iter().position(|p| p.id == id) {
            let gone = self.parts.remove(i).joint_id;
            if !self.parts.iter().any(|p| p.joint_id == gone) {
                self.joints.retain(|j| Some(&j.id) != gone.as_ref());
            }
        }
    }
    /// A little house on wheels, to start from.
    pub fn starter() -> StageObject {
        use crate::model::Material as M;
        let mut s = StageObject {
            id: String::new(),
            name: "House on wheels".into(),
            kind: ObjectKind::Compound,
            walls: Vec::new(),
            surfaces: SurfaceMap::default(),
            dimensions: Dimensions3D { width_m: 2.0, height_m: 2.0, depth_m: 1.5 },
            transform: StageTransform { position_m: Vec3::default(), rotation_deg: Vec3::default(), scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 } },
            caster_base: Some(CasterBase { enabled: true, wheel_count: 4, wheel_radius_m: 0.06, brakes_locked: false, travel_bounds: None }),
            porch: Some(PorchSpec { side: CardinalSide::Front, depth_m: 0.7, width_m: None, column_count: 2, step_height_m: 0.12, include_in_roof_span: true, roof: None }),
            parts: Vec::new(),
            joints: Vec::new(),
            roof: RoofSpec { active_style: RoofStyle::GablePitched, pitch_deg: 38.0, overhang_m: 0.12, ridge_along_width: false, cladding: SurfaceStyle::new(M::PaintedWood, [122, 62, 50]), suggested_styles: Vec::new() },
        };
        s.add(NewPart::Door, CardinalSide::Front);
        s.add(NewPart::HingedFlat, CardinalSide::Right);
        s.add(NewPart::SlidingWindow, CardinalSide::Left);
        let l = s.add(NewPart::Sconce, CardinalSide::Front);
        if let Some(p) = s.parts.iter_mut().find(|p| p.id == l) {
            p.local_offset_m.x = 0.72;
        }
        s
    }
}
