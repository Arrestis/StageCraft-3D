// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Project data: venue, rigging, lights, set pieces and scene states.
//!
//! Coordinates (metres): X runs across the stage (+X = stage left = house right),
//! Y is up (0 = stage deck at the setting line), Z runs up/down stage
//! (0 = setting line behind the proscenium, negative = upstage, positive = towards the audience).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VenueKind {
    Proscenium,
    BlackBox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurtainStyle {
    /// Two halves that draw apart to the sides.
    Traveller,
    /// One curtain that flies straight up out of view.
    Guillotine,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Venue {
    pub key: String,
    pub name: String,
    pub location: String,
    pub notes: String,
    pub kind: VenueKind,
    pub capacity: u32,
    /// Proscenium (or playing-area) opening width.
    pub pros_width: f32,
    pub pros_height: f32,
    /// Setting line to back wall.
    pub stage_depth: f32,
    /// Offstage wing width on each side of the opening.
    pub wing_width: f32,
    /// Forestage in front of the setting line.
    pub apron_depth: f32,
    /// Stage-floor-to-grid height; 0 = no fly tower (dead-hung pipes only).
    pub grid_height: f32,
    /// Highest a dead-hung pipe can go when there is no fly tower.
    pub pipe_height: f32,
    pub fly_lines: u32,
    pub fly_system: String,
    /// Stage rake in degrees (rises upstage).
    pub rake_deg: f32,
    /// Stage floor height above the front of the auditorium.
    pub stage_height: f32,
    pub has_pit: bool,
    pub pit_width: f32,
    pub pit_depth: f32,
    pub pit_is_lift: bool,
    pub has_revolve: bool,
    pub revolve_diameter: f32,
    pub revolve_z: f32,
    pub has_stage_lift: bool,
    pub lift_width: f32,
    pub lift_depth: f32,
    pub lift_x: f32,
    pub lift_z: f32,
    pub has_crossover: bool,
    pub has_house_steps: bool,
    pub curtain_style: CurtainStyle,
    pub house_width: f32,
    /// Rise per seat row in the auditorium (0 = flat floor).
    pub house_rise_per_row: f32,
    pub fly_gallery_height: f32,
    /// How much of this preset is confirmed by published specs.
    pub confidence: String,
    /// Open end stage: no proscenium arch, just a low lighting bulkhead across the front
    /// and a flat ceiling over the stage at `pros_height`.
    #[serde(default)]
    pub open_end_stage: bool,
    /// Lowered ceiling (soffit) on the stage-left side: width from the SL wall, and its
    /// height at the wall (it slopes up to the main ceiling). 0 = none.
    #[serde(default)]
    pub sl_soffit_width: f32,
    #[serde(default)]
    pub sl_soffit_height: f32,
    /// Black deck, charcoal walls, grey timber house walls (studio look).
    #[serde(default)]
    pub dark_room: bool,
    /// Seats per row (0 = worked out from the house width).
    #[serde(default)]
    pub seats_per_row_fixed: u32,
    /// Aisle layout: 0 = centre aisle(s); 1 = one side aisle on house right (stage-left side).
    #[serde(default)]
    pub side_aisle: bool,
    /// Draw a control box (bio box) at the back of the house.
    #[serde(default)]
    pub control_box: bool,
    /// Sound, lighting and comms equipment in the venue.
    #[serde(default)]
    pub tech_notes: String,
    /// Colours and finishes of the room.
    #[serde(default)]
    pub look: RoomLook,
    /// Raised side galleries (balconies) along both house walls.
    #[serde(default)]
    pub side_galleries: bool,
    /// A balcony / gallery across the back of the house.
    #[serde(default)]
    pub rear_gallery: bool,
    /// Aisle stairs on both sides of one central seating block.
    #[serde(default)]
    pub aisles_both_sides: bool,
    /// A cross aisle after this many rows (0 = none).
    #[serde(default)]
    pub cross_aisle_after: u32,
    /// Front-of-house lighting bridge / gallery, distance from the setting line (0 = automatic).
    #[serde(default)]
    pub foh_dist: f32,
    /// Side-wall perch positions near the stage, distance from the setting line (0 = none).
    #[serde(default)]
    pub perch_dist: f32,
    /// Side-wall FOH booms further back in the house, distance from the setting line (0 = none).
    #[serde(default)]
    pub foh_boom_dist: f32,
    /// Projection screens either side of the stage opening.
    #[serde(default)]
    pub side_screens: bool,
}

/// The finishes of a room: walls, proscenium, seats and floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoomLook {
    /// Maroon walls, red seats and a gilded proscenium.
    #[default]
    Classic,
    /// Black deck, charcoal walls, grey timber house (studio).
    Studio,
    /// Converted church: dark oak panelling, cream walls, timber roof, red velvet seats.
    TimberChurch,
    /// Teal walls with gold trim, light timber proscenium, red-carpeted aisle stairs.
    TealGold,
    /// Large hall: timber walls and slatted ceiling, black-draped stage, dark seats.
    TimberHall,
    /// Grand house: deep red and gold.
    RedGilt,
}

impl RoomLook {
    pub const ALL: [RoomLook; 6] = [
        RoomLook::Classic,
        RoomLook::Studio,
        RoomLook::TimberChurch,
        RoomLook::TealGold,
        RoomLook::TimberHall,
        RoomLook::RedGilt,
    ];
    pub fn label(self) -> &'static str {
        match self {
            RoomLook::Classic => "Classic (maroon & gold)",
            RoomLook::Studio => "Studio (black & charcoal)",
            RoomLook::TimberChurch => "Converted church (oak panels)",
            RoomLook::TealGold => "Teal & gold",
            RoomLook::TimberHall => "Timber hall",
            RoomLook::RedGilt => "Grand red & gilt",
        }
    }
}

/// Colours used to draw a room.
pub struct Palette {
    pub deck: [u8; 3],
    pub stage_wall: [u8; 3],
    pub pros: [u8; 3],
    pub trim: [u8; 3],
    pub house_wall: [u8; 3],
    /// Lower wall panelling up to 1.4 m.
    pub wainscot: Option<[u8; 3]>,
    /// A thin rail along the house walls.
    pub rail: Option<[u8; 3]>,
    pub carpet: [u8; 3],
    pub seat: [u8; 3],
    pub riser: [u8; 3],
    pub tread: [u8; 3],
    pub steps: [u8; 3],
    pub ceiling: Option<[u8; 3]>,
    /// Individual seats with frames (rather than long seat blocks).
    pub separate_seats: bool,
}

impl Venue {
    pub fn palette(&self) -> Palette {
        let look = if self.dark_room && self.look == RoomLook::Classic { RoomLook::Studio } else { self.look };
        let mut p = Palette {
            deck: [66, 58, 52],
            stage_wall: [46, 45, 50],
            pros: [92, 30, 38],
            trim: [168, 134, 72],
            house_wall: [74, 46, 50],
            wainscot: None,
            rail: None,
            carpet: [58, 30, 34],
            seat: [128, 26, 36],
            riser: [44, 36, 38],
            tread: [164, 122, 74],
            steps: [54, 48, 44],
            ceiling: None,
            separate_seats: false,
        };
        match look {
            RoomLook::Classic => {}
            RoomLook::Studio => {
                p.deck = [34, 34, 38];
                p.stage_wall = [54, 54, 58];
                p.house_wall = [96, 96, 100];
                p.carpet = [40, 38, 42];
                p.seat = [176, 30, 36];
                p.riser = [46, 44, 48];
                p.steps = [30, 30, 34];
                p.separate_seats = true;
            }
            RoomLook::TimberChurch => {
                p.deck = [58, 50, 44];
                p.stage_wall = [40, 38, 40];
                p.pros = [98, 66, 38];
                p.trim = [130, 90, 50];
                p.house_wall = [212, 198, 166];
                p.wainscot = Some([92, 60, 36]);
                p.carpet = [96, 24, 30];
                p.seat = [158, 22, 32];
                p.riser = [76, 40, 34];
                p.tread = [120, 84, 52];
                p.steps = [60, 44, 34];
                p.ceiling = Some([104, 70, 42]);
                p.separate_seats = true;
            }
            RoomLook::TealGold => {
                p.deck = [36, 34, 36];
                p.stage_wall = [30, 30, 34];
                p.pros = [178, 138, 90];
                p.trim = [206, 168, 82];
                p.house_wall = [24, 92, 112];
                p.rail = Some([206, 168, 82]);
                p.carpet = [150, 32, 42];
                p.seat = [128, 24, 36];
                p.riser = [150, 32, 42];
                p.tread = [204, 164, 92];
                p.steps = [40, 36, 38];
                p.ceiling = Some([40, 46, 52]);
                p.separate_seats = true;
            }
            RoomLook::TimberHall => {
                p.deck = [44, 40, 38];
                p.stage_wall = [26, 26, 30];
                p.pros = [40, 38, 42];
                p.trim = [150, 120, 80];
                p.house_wall = [186, 148, 102];
                p.carpet = [126, 100, 74];
                p.seat = [38, 38, 44];
                p.riser = [110, 92, 74];
                p.tread = [172, 132, 86];
                p.steps = [44, 42, 46];
                p.ceiling = Some([150, 112, 72]);
            }
            RoomLook::RedGilt => {
                p.pros = [118, 24, 34];
                p.trim = [204, 164, 72];
                p.house_wall = [104, 28, 36];
                p.rail = Some([204, 164, 72]);
                p.carpet = [92, 20, 28];
                p.seat = [168, 28, 40];
                p.riser = [70, 20, 26];
                p.ceiling = Some([86, 30, 34]);
            }
        }
        p
    }
    /// Distance from the first row to the front of row r (includes any cross aisle).
    pub fn row_offset(&self, r: u32) -> f32 {
        let gap = if self.cross_aisle_after > 0 && r >= self.cross_aisle_after { 1.2 } else { 0.0 };
        r as f32 * 0.92 + gap
    }
    /// Floor height (relative to the house floor at the front) of row r.
    pub fn row_rise(&self, r: u32) -> f32 {
        r as f32 * self.house_rise_per_row
    }
    pub fn stage_width(&self) -> f32 {
        self.pros_width + 2.0 * self.wing_width
    }
    pub fn has_fly_tower(&self) -> bool {
        self.grid_height > 0.5
    }
    /// Highest point a batten pipe can reach.
    pub fn max_trim(&self) -> f32 {
        if self.has_fly_tower() {
            (self.grid_height - 0.6).max(2.0)
        } else {
            self.pipe_height.max(2.0)
        }
    }
    /// Height of the stage deck surface at upstage distance z (rake rises upstage).
    pub fn deck_y(&self, z: f32) -> f32 {
        if z < 0.0 {
            (-z).min(self.stage_depth) * self.rake_deg.to_radians().tan()
        } else {
            0.0
        }
    }
    pub fn house_start_z(&self) -> f32 {
        self.apron_depth + if self.has_pit { self.pit_depth } else { 0.8 } + 0.6
    }
    pub fn seats_per_row(&self) -> u32 {
        if self.seats_per_row_fixed > 0 {
            return self.seats_per_row_fixed;
        }
        (((self.house_width - 3.0).max(3.0)) / 0.52) as u32
    }
    /// Ceiling height over the stage at offset x, where the room has a low ceiling
    /// (open end stage). None = fly tower / tall stage house.
    pub fn ceiling_at(&self, x: f32) -> Option<f32> {
        if !self.open_end_stage {
            return None;
        }
        let hw = self.stage_width() * 0.5;
        let main = self.pros_height;
        if self.sl_soffit_width > 0.05 && self.sl_soffit_height > 0.5 {
            let inner = hw - self.sl_soffit_width;
            if x > inner {
                let t = ((x - inner) / self.sl_soffit_width).clamp(0.0, 1.0);
                return Some(main + (self.sl_soffit_height - main) * t);
            }
        }
        Some(main)
    }
    pub fn rows(&self) -> u32 {
        let spr = self.seats_per_row().max(1);
        ((self.capacity + spr - 1) / spr).max(2)
    }
    pub fn house_depth(&self) -> f32 {
        self.row_offset(self.rows()) + 2.5 + if self.rear_gallery { 0.8 } else { 0.0 }
    }
    pub fn tower_height(&self) -> f32 {
        if self.open_end_stage && !self.has_fly_tower() {
            self.pros_height
        } else if self.has_fly_tower() {
            self.grid_height + 1.5
        } else {
            self.pipe_height + 1.2
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattenKind {
    HouseCurtain,
    Lighting,
    Border,
    Legs,
    LegsAndBorder,
    Drop,
    Tabs,
    Cyclorama,
    Scenery,
    Scrim,
    Gauze,
    Portal,
    Tormentors,
}

impl BattenKind {
    pub fn label(self) -> &'static str {
        match self {
            BattenKind::HouseCurtain => "FOH curtain",
            BattenKind::Lighting => "Lighting bar",
            BattenKind::Border => "Border",
            BattenKind::Legs => "Legs",
            BattenKind::LegsAndBorder => "Legs & border",
            BattenKind::Drop => "Stage cloth",
            BattenKind::Scrim => "Scrim",
            BattenKind::Gauze => "Gauze",
            BattenKind::Portal => "Portal",
            BattenKind::Tormentors => "Tormentors",
            BattenKind::Tabs => "Black tabs",
            BattenKind::Cyclorama => "Cyclorama",
            BattenKind::Scenery => "Scenery bar",
        }
    }
    pub const ALL: [BattenKind; 13] = [
        BattenKind::HouseCurtain,
        BattenKind::Lighting,
        BattenKind::Border,
        BattenKind::Legs,
        BattenKind::LegsAndBorder,
        BattenKind::Drop,
        BattenKind::Tabs,
        BattenKind::Cyclorama,
        BattenKind::Scenery,
        BattenKind::Scrim,
        BattenKind::Gauze,
        BattenKind::Portal,
        BattenKind::Tormentors,
    ];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Batten {
    pub name: String,
    pub kind: BattenKind,
    /// Distance upstage of the setting line (positive number).
    pub dist: f32,
    /// Pipe height above the deck (the trim).
    pub height: f32,
    /// Height of the hanging goods (border, drop, legs...).
    pub goods_h: f32,
    pub color: [u8; 3],
    /// For curtains/tabs: 0 = closed, 1 = fully open.
    pub open: f32,
    pub visible: bool,
    /// Masking opening between the legs, or the width of a drop / screen (0 = automatic).
    #[serde(default)]
    pub opening: f32,
    /// Border height for legs & border lines (0 = automatic).
    #[serde(default)]
    pub border_h: f32,
    #[serde(default)]
    pub cloth: Cloth,
}

impl Batten {
    /// Trim where the goods just touch the deck.
    pub fn in_trim(&self) -> f32 {
        match self.kind {
            BattenKind::Lighting | BattenKind::Scenery => 4.0,
            BattenKind::Border => self.goods_h + 3.0,
            _ => self.goods_h + 0.02,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightKind {
    Profile,
    Fresnel,
    Pc,
    Par,
    Flood,
    LedWash,
    MovingSpot,
    MovingBeam,
    FollowSpot,
    Practical,
    Hazer,
    Fogger,
    SpeakerSmall,
    Speaker,
    SpeakerLarge,
    Subwoofer,
    LineArray,
    Monitor,
    Microphone,
    MicBoom,
    /// Practicals and effects lighting.
    Neon,
    Strobe,
    Blacklight,
    MirrorBall,
    /// Theatrical effects.
    Laser,
    SilkFlames,
    /// A pyrotechnic or non-pyro stage effect device (which one is in `Light.effect`).
    Pyro,
}

impl LightKind {
    /// (name, short name, usual beam in degrees, DMX channels)
    fn facts(self) -> (&'static str, &'static str, f32, u16) {
        match self {
            LightKind::Profile => ("Profile / ellipsoidal spot", "Profile", 26.0, 1),
            LightKind::Fresnel => ("Fresnel (soft edge)", "Fresnel", 45.0, 1),
            LightKind::Pc => ("PC (pebble convex)", "PC", 36.0, 1),
            LightKind::Par => ("PAR can", "PAR", 30.0, 1),
            LightKind::Flood => ("Flood (cyc flood or groundrow)", "Flood", 80.0, 1),
            LightKind::LedWash => ("LED wash (broad soft colour)", "LED wash", 55.0, 8),
            LightKind::MovingSpot => ("Moving head spot (gobos and zoom)", "Mover spot", 18.0, 16),
            LightKind::MovingBeam => ("Moving head beam (tight shaft of light)", "Mover beam", 4.0, 14),
            LightKind::FollowSpot => ("Follow spot", "Follow spot", 8.0, 0),
            LightKind::Practical => ("Practical (a lamp on the set)", "Practical", 90.0, 1),
            LightKind::Hazer => ("Hazer (fine mist that shows the beams)", "Hazer", 30.0, 2),
            LightKind::Fogger => ("Fogger / smoke machine (thick clouds)", "Fogger", 30.0, 1),
            LightKind::SpeakerSmall => ("Small speaker (8 inch)", "Small speaker", 90.0, 0),
            LightKind::Speaker => ("PA speaker (12 inch)", "Speaker", 90.0, 0),
            LightKind::SpeakerLarge => ("Large speaker (15 inch)", "Large speaker", 90.0, 0),
            LightKind::Subwoofer => ("Subwoofer", "Subwoofer", 90.0, 0),
            LightKind::LineArray => ("Line array (hung stack)", "Line array", 90.0, 0),
            LightKind::Monitor => ("Foldback wedge", "Foldback", 90.0, 0),
            LightKind::Microphone => ("Microphone on a straight stand", "Mic stand", 30.0, 0),
            LightKind::MicBoom => ("Microphone on a boom stand", "Mic boom stand", 30.0, 0),
            LightKind::Neon => ("Neon sign", "Neon", 120.0, 1),
            LightKind::Strobe => ("Strobe", "Strobe", 90.0, 2),
            LightKind::Blacklight => ("UV blacklight", "UV", 100.0, 1),
            LightKind::MirrorBall => ("Mirror ball with pinspot", "Mirror ball", 6.0, 1),
            LightKind::Laser => ("Laser", "Laser", 30.0, 4),
            LightKind::SilkFlames => ("Silk flames", "Silk flames", 30.0, 1),
            LightKind::Pyro => ("Pyrotechnic / stage effect", "Pyro", 30.0, 1),
        }
    }
    pub fn label(self) -> &'static str {
        self.facts().0
    }
    /// Short name for patch lists.
    pub fn short(self) -> &'static str {
        self.facts().1
    }
    pub fn default_beam(self) -> f32 {
        self.facts().2
    }
    /// DMX channels the fixture uses (0 = not on DMX).
    pub fn footprint(self) -> u16 {
        self.facts().3
    }
    /// A light, rather than haze, sound or other equipment.
    pub fn is_lantern(self) -> bool {
        use LightKind::*;
        matches!(self, Profile | Fresnel | Pc | Par | Flood | LedWash | MovingSpot | MovingBeam | FollowSpot | Practical | Neon | Strobe | Blacklight | MirrorBall)
    }
    /// Effects and pyrotechnics that are fired on a cue.
    pub fn is_effect(self) -> bool {
        matches!(self, LightKind::Laser | LightKind::SilkFlames | LightKind::Pyro)
    }
    /// Gives out light (a beam and a pool on the stage).
    pub fn emits_light(self) -> bool {
        self.is_lantern()
    }
    pub fn makes_fog(self) -> bool {
        matches!(self, LightKind::Hazer | LightKind::Fogger)
    }
    /// Can be piled up.
    pub fn stacks(self) -> bool {
        use LightKind::*;
        matches!(self, SpeakerSmall | Speaker | SpeakerLarge | Subwoofer | LineArray)
    }
    /// Takes a gobo (a pattern in the beam).
    pub fn takes_gobo(self) -> bool {
        matches!(self, LightKind::Profile | LightKind::MovingSpot | LightKind::MovingBeam)
    }
    /// Mixes its own colour (no gel needed).
    pub fn mixes_colour(self) -> bool {
        matches!(self, LightKind::LedWash | LightKind::MovingSpot | LightKind::MovingBeam)
    }
    /// The lanterns.
    pub const ALL: [LightKind; 8] = [
        LightKind::Profile,
        LightKind::Fresnel,
        LightKind::Pc,
        LightKind::Par,
        LightKind::Flood,
        LightKind::LedWash,
        LightKind::MovingSpot,
        LightKind::MovingBeam,
    ];
}

/// How far a follow spot's iris is closed, by how much of a person it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Iris {
    #[default]
    Open,
    Head,
    HeadAndShoulders,
    Waist,
    HalfBody,
    ThreeQuarterBody,
    FullBody,
    Group,
}

impl Iris {
    pub const ALL: [(Iris, &'static str); 8] = [
        (Iris::Head, "Head"),
        (Iris::HeadAndShoulders, "Head and Shoulders"),
        (Iris::Waist, "Waist"),
        (Iris::HalfBody, "Half Body"),
        (Iris::ThreeQuarterBody, "Three Quarter Body"),
        (Iris::FullBody, "Full Body"),
        (Iris::Group, "Group"),
        (Iris::Open, "Use the beam slider"),
    ];
    /// The pool's width and the height of its middle, on someone 1.75 m tall.
    pub fn size(self) -> Option<(f32, f32)> {
        Some(match self {
            Iris::Open => return None,
            Iris::Head => (0.45, 1.6),
            Iris::HeadAndShoulders => (0.75, 1.48),
            Iris::Waist => (1.0, 1.35),
            Iris::HalfBody => (1.25, 1.25),
            Iris::ThreeQuarterBody => (1.6, 1.1),
            Iris::FullBody => (2.1, 0.9),
            Iris::Group => (4.2, 0.9),
        })
    }
}

/// Something a moving head does by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightFx {
    #[default]
    None,
    Pulse,
    Strobe,
    ColourWheel,
    Sweep,
}

impl LightFx {
    pub const ALL: [LightFx; 5] = [LightFx::None, LightFx::Pulse, LightFx::Strobe, LightFx::ColourWheel, LightFx::Sweep];
    pub fn label(self) -> &'static str {
        match self {
            LightFx::None => "None",
            LightFx::Pulse => "Pulse",
            LightFx::Strobe => "Strobe",
            LightFx::ColourWheel => "Colour wheel",
            LightFx::Sweep => "Sweep the stage",
        }
    }
}

/// What a cloth is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cloth {
    #[default]
    Usual,
    Velour,
    WoolSerge,
    Canvas,
    Muslin,
    Sharkstooth,
    Gauze,
    Solid,
}

impl Cloth {
    pub const ALL: [Cloth; 8] = [Cloth::Usual, Cloth::Velour, Cloth::WoolSerge, Cloth::Canvas, Cloth::Muslin, Cloth::Sharkstooth, Cloth::Gauze, Cloth::Solid];
    pub fn label(self) -> &'static str {
        match self {
            Cloth::Usual => "The usual",
            Cloth::Velour => "Velour",
            Cloth::WoolSerge => "Wool serge",
            Cloth::Canvas => "Canvas",
            Cloth::Muslin => "Muslin",
            Cloth::Sharkstooth => "Sharkstooth scrim",
            Cloth::Gauze => "Gauze",
            Cloth::Solid => "Painted ply",
        }
    }
    /// How solid it looks, and how much it shines.
    pub fn look(self, kind: BattenKind) -> (f32, f32) {
        match (self, kind) {
            (Cloth::Usual, BattenKind::Scrim) | (Cloth::Sharkstooth, _) => (0.6, 0.0),
            (Cloth::Usual, BattenKind::Gauze) | (Cloth::Gauze, _) => (0.35, 0.0),
            (Cloth::Muslin, _) => (0.94, 0.0),
            (Cloth::Velour, _) => (1.0, 0.1),
            (Cloth::Solid, _) => (1.0, 0.15),
            _ => (1.0, 0.02),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LightMount {
    /// Hung on a batten at offset x.
    Batten { index: usize, x: f32 },
    /// Fixed position: FOH bridge, booms, ladders.
    Fixed { pos: [f32; 3], position_name: String },
    /// Clamped to a piece of the venue's own rigging (bar, boom, stand, truss) at a distance
    /// along it (across a bar, up a boom).
    Rig { id: u32, along: f32 },
}

/// Where a fixture sits in the DMX world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dmx {
    /// Console channel number (0 = not given one yet).
    pub channel: u32,
    /// DMX universe, from 1.
    pub universe: u16,
    /// Start address in the universe, 1-512 (0 = unpatched).
    pub address: u16,
}

impl Default for Dmx {
    fn default() -> Self {
        Dmx { channel: 0, universe: 1, address: 0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light {
    pub name: String,
    pub kind: LightKind,
    pub mount: LightMount,
    pub target: [f32; 3],
    pub beam_deg: f32,
    pub intensity: f32,
    pub color: [f32; 3],
    #[serde(default)]
    pub dmx: Dmx,
    /// Gel number and name, e.g. "L201 Full CT Blue" (empty = open white / no colour).
    #[serde(default)]
    pub gel: String,
    /// Gobo pattern (index into `GOBOS`, 0 = none).
    #[serde(default)]
    pub gobo: u8,
    /// What it is focused on, in words ("DSC chair", "cyc").
    #[serde(default)]
    pub focus: String,
    /// 0 = soft edge, 1 = hard (below 0 = the usual for its kind).
    #[serde(default = "usual_edge")]
    pub edge: f32,
    /// Follow spots: how much of a person the pool shows.
    #[serde(default)]
    pub iris: Iris,
    /// The set piece or actor it follows, by piece id.
    #[serde(default)]
    pub track: Option<u32>,
    #[serde(default)]
    pub fx: LightFx,
    #[serde(default)]
    pub prism: bool,
    /// Practicals: the set piece that is the lamp, by piece id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece: Option<u32>,
    /// How many are piled up (speakers).
    #[serde(default = "one")]
    pub stack: u8,
    /// The lighting library model it is (`fixtures::MODELS`; empty = a plain fixture of its kind).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    /// Barn doors (Fresnels and PCs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barn: Option<crate::fixtures::Barn>,
    /// Multi-cell floods: each cell's level and colour.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<crate::fixtures::Cell>,
    /// Theatrical effects and pyrotechnics: the device and how it is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<crate::fixtures::Effect>,
}

fn usual_edge() -> f32 {
    -1.0
}
fn one() -> u8 {
    1
}

impl Light {
    /// DMX channels it uses: its library model's, or its kind's.
    pub fn footprint(&self) -> u16 {
        crate::fixtures::of(self).map(|m| m.dmx).unwrap_or(self.kind.footprint())
    }
    /// Barn doors that are on.
    pub fn barn_on(&self) -> Option<&crate::fixtures::Barn> {
        self.barn.as_ref().filter(|b| b.on())
    }
    /// How hard its edge is.
    pub fn edge_now(&self) -> f32 {
        if self.edge >= 0.0 {
            return self.edge.min(1.0);
        }
        match self.kind {
            LightKind::Profile | LightKind::MovingSpot | LightKind::FollowSpot => 0.85,
            LightKind::MovingBeam => 0.9,
            LightKind::Par | LightKind::Pc => 0.6,
            LightKind::LedWash => 0.1,
            LightKind::Fresnel => 0.3,
            _ => 0.25,
        }
    }
}

impl Default for Light {
    fn default() -> Self {
        Light {
            name: "Light".into(),
            kind: LightKind::Fresnel,
            mount: LightMount::Fixed { pos: [0.0, 5.0, 0.0], position_name: String::new() },
            target: [0.0, 0.0, -2.0],
            beam_deg: 40.0,
            intensity: 0.8,
            color: [1.0, 0.95, 0.85],
            dmx: Dmx::default(),
            gel: String::new(),
            gobo: 0,
            focus: String::new(),
            edge: -1.0,
            iris: Iris::Open,
            track: None,
            fx: LightFx::None,
            prism: false,
            piece: None,
            stack: 1,
            model: String::new(),
            barn: None,
            cells: Vec::new(),
            effect: None,
        }
    }
}

/// Common lighting gels (L = Lee, R = Rosco) with an approximate colour of the light through them.
pub const GEL_LIBRARY: [(&str, [f32; 3]); 52] = [
    ("Open white (no colour)", [1.0, 0.96, 0.9]),
    ("L201 Full CT Blue", [0.70, 0.82, 1.0]),
    ("L202 Half CT Blue", [0.84, 0.90, 1.0]),
    ("L203 Quarter CT Blue", [0.92, 0.94, 1.0]),
    ("L204 Full CT Orange", [1.0, 0.72, 0.45]),
    ("L205 Half CT Orange", [1.0, 0.82, 0.62]),
    ("L206 Quarter CT Orange", [1.0, 0.89, 0.76]),
    ("L147 Apricot", [1.0, 0.68, 0.48]),
    ("L152 Pale Gold", [1.0, 0.86, 0.66]),
    ("L162 Bastard Amber", [1.0, 0.84, 0.72]),
    ("L101 Yellow", [1.0, 0.92, 0.3]),
    ("L105 Orange", [1.0, 0.55, 0.12]),
    ("L106 Primary Red", [1.0, 0.08, 0.08]),
    ("L026 Bright Red", [0.95, 0.06, 0.18]),
    ("L128 Bright Pink", [1.0, 0.25, 0.62]),
    ("L180 Dark Lavender", [0.55, 0.38, 1.0]),
    ("L181 Congo Blue", [0.28, 0.12, 0.85]),
    ("L119 Dark Blue", [0.12, 0.25, 1.0]),
    ("L132 Medium Blue", [0.18, 0.48, 1.0]),
    ("L117 Steel Blue", [0.68, 0.88, 1.0]),
    ("L139 Primary Green", [0.12, 0.75, 0.2]),
    ("L124 Dark Green", [0.1, 0.62, 0.38]),
    ("L103 Straw", [1.00, 0.95, 0.75]),
    ("L107 Light Rose", [1.00, 0.60, 0.65]),
    ("L115 Peacock Blue", [0.00, 0.78, 0.72]),
    ("L134 Golden Amber", [1.00, 0.50, 0.22]),
    ("L135 Deep Golden Amber", [1.00, 0.36, 0.10]),
    ("L161 Slate Blue", [0.36, 0.60, 1.00]),
    ("L195 Zenith Blue", [0.05, 0.10, 0.80]),
    ("L036 Medium Pink", [1.00, 0.55, 0.75]),
    ("R02 Bastard Amber", [1.00, 0.84, 0.70]),
    ("R08 Pale Gold", [1.00, 0.90, 0.68]),
    ("R16 Light Amber", [1.00, 0.80, 0.42]),
    ("R19 Fire", [1.00, 0.30, 0.10]),
    ("R20 Medium Amber", [1.00, 0.62, 0.20]),
    ("R22 Deep Amber", [1.00, 0.42, 0.08]),
    ("R26 Light Red", [1.00, 0.12, 0.14]),
    ("R27 Medium Red", [0.80, 0.03, 0.06]),
    ("R33 No Color Pink", [1.00, 0.80, 0.84]),
    ("R36 Medium Pink", [1.00, 0.48, 0.66]),
    ("R44 Middle Rose", [1.00, 0.35, 0.70]),
    ("R48 Rose Purple", [0.72, 0.30, 0.85]),
    ("R54 Special Lavender", [0.82, 0.72, 1.00]),
    ("R59 Indigo", [0.30, 0.10, 0.80]),
    ("R60 No Color Blue", [0.80, 0.88, 1.00]),
    ("R68 Parry Sky Blue", [0.28, 0.58, 1.00]),
    ("R74 Night Blue", [0.10, 0.12, 0.75]),
    ("R80 Primary Blue", [0.06, 0.25, 0.95]),
    ("R83 Medium Blue", [0.10, 0.30, 0.85]),
    ("R88 Light Green", [0.72, 1.00, 0.50]),
    ("R90 Dark Yellow Green", [0.10, 0.60, 0.12]),
    ("R95 Medium Blue Green", [0.00, 0.62, 0.60]),
];

/// Gobo patterns the 3D preview can project.
pub const GOBOS: [&str; 11] = ["None", "Leaf breakup", "Window panes", "Stars", "Water ripple", "Blinds / bars", "Dots", "Square window", "Arch window", "Door", "Cross / crucifix"];

/// Kinds of rigging you can add anywhere in the venue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RigKind {
    /// Front-of-house lighting bar over the audience.
    FohBar,
    /// Stage electric (LX bar) over the stage.
    LxBar,
    /// Box truss span hung horizontally.
    Truss,
    /// Upright boom pipe on a floor base (side light).
    SideBoom,
    /// Ladder of pipes hung at the side of the stage.
    Ladder,
    /// Tripod for a speaker.
    SpeakerStand,
    /// Floor stand (tripod) for a fixture or speaker.
    FloorStand,
    /// Upright box-truss tower.
    TrussTower,
    /// Motorised winch / chain hoist; can carry a bar or truss.
    Winch,
    /// Black masking leg (standing curtain).
    MaskingLeg,
    /// Black masking border (hanging curtain).
    MaskingBorder,
}

impl RigKind {
    pub const ALL: [RigKind; 11] = [
        RigKind::FohBar,
        RigKind::LxBar,
        RigKind::Truss,
        RigKind::SideBoom,
        RigKind::Ladder,
        RigKind::FloorStand,
        RigKind::SpeakerStand,
        RigKind::TrussTower,
        RigKind::Winch,
        RigKind::MaskingLeg,
        RigKind::MaskingBorder,
    ];
    pub fn label(self) -> &'static str {
        match self {
            RigKind::FohBar => "FOH bar",
            RigKind::LxBar => "LX bar (stage electric)",
            RigKind::Truss => "Truss span",
            RigKind::SideBoom => "Lighting boom",
            RigKind::Ladder => "Lighting ladder",
            RigKind::SpeakerStand => "Speaker stand",
            RigKind::FloorStand => "Floor stand",
            RigKind::TrussTower => "Truss tower",
            RigKind::Winch => "Motorised winch",
            RigKind::MaskingLeg => "Masking leg",
            RigKind::MaskingBorder => "Masking border",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            RigKind::FohBar | RigKind::LxBar => "━",
            RigKind::Truss => "▤",
            RigKind::SideBoom => "┃",
            RigKind::FloorStand | RigKind::SpeakerStand => "⅄",
            RigKind::Ladder => "▥",
            RigKind::TrussTower => "▥",
            RigKind::Winch => "⚙",
            RigKind::MaskingLeg | RigKind::MaskingBorder => "▮",
        }
    }
    /// Lies horizontally (fixtures spread along its length).
    pub fn is_bar(self) -> bool {
        matches!(self, RigKind::FohBar | RigKind::LxBar | RigKind::Truss)
    }
    /// Stands upright (fixtures go up its height).
    pub fn is_upright(self) -> bool {
        matches!(self, RigKind::SideBoom | RigKind::Ladder | RigKind::FloorStand | RigKind::SpeakerStand | RigKind::TrussTower)
    }
    /// Fixtures can be clamped to it.
    pub fn holds_fixtures(self) -> bool {
        self.is_bar() || self.is_upright()
    }
}

/// A piece of rigging placed by the user: a bar, boom, stand, truss, winch or masking.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RigItem {
    pub id: u32,
    pub name: String,
    pub kind: RigKind,
    /// Centre of a bar / masking piece, or the foot of a boom, stand or tower (x, y, z).
    /// For bars and borders y is the trim height; for a winch it is the motor height.
    pub pos: [f32; 3],
    /// Turn about the vertical axis, degrees (0 = parallel to the setting line).
    pub rot: f32,
    /// Length of a bar or truss, height of a boom / stand / tower, width of masking.
    pub length: f32,
    /// Drop of masking, or a winch's cable length.
    pub drop: f32,
    /// Colour of masking.
    pub color: [u8; 3],
    pub visible: bool,
    /// A winch can carry a bar or truss: the bar's trim follows the winch.
    #[serde(default)]
    pub carries: Option<u32>,
}

impl RigItem {
    /// World position of a point `along` this item (across a bar, up an upright).
    pub fn point_along(&self, along: f32) -> [f32; 3] {
        let (s, c) = self.rot.to_radians().sin_cos();
        if self.kind.is_upright() {
            // Fixtures sit on a short side arm facing the stage.
            [self.pos[0], self.pos[1] + along.clamp(0.2, self.length.max(0.3)), self.pos[2]]
        } else {
            let a = along.clamp(-self.length * 0.5, self.length * 0.5);
            [self.pos[0] + a * c, self.pos[1] - 0.3, self.pos[2] - a * s]
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    Box,
    Cylinder,
    Cone,
    Sphere,
    /// Wedge rising towards the back (-z).
    Ramp,
    /// Solid stair unit rising towards the back (-z).
    Stairs(u8),
    /// The panel above a semicircular arch opening.
    ArchTop,
    /// Triangular prism (the end of a house-style roof): the triangles face front and back.
    Gable,
    /// Two roof slopes over a gable; the number is the inside size as a share of the outside.
    GableShell(f32),
    /// Four-sided roof; the number is the ridge length as a share of the depth (0 = a point).
    Hip(f32),
    /// Box with a smaller top: the top's width and depth as a share of the bottom's.
    Bevel(f32, f32),
    /// Ring sector: inside radius as a share of the outside, and how far round in degrees.
    Arc(f32, f32),
    /// The curved panel above a rounded arch (inside share, degrees).
    ArcArch(f32, f32),
    /// Ring sector that climbs as it goes round (inside share, degrees, own thickness).
    Helix(f32, f32, f32),
    /// Half ball (degrees round: 360 whole, 180 half a dome).
    Dome(f32),
    /// Half barrel lying front to back; the number is its hollow as a share of the whole.
    Vault(f32),
    /// The panel above a pointed arch.
    GothicTop,
    /// Square panel with a round hole.
    RoundHole,
    /// Round post; the number is its top width as a share of its bottom.
    Taper(f32),
    /// Leaning branch (how much thinner at the top, thickness as a share of its width).
    Limb(f32, f32),
    /// Round bar lying left to right.
    Roll,
    /// Bar rising to the back; the number is its thickness as a share of its height.
    Slant(f32),
    /// Pleated cloth with this many folds.
    Drape(f32),
    /// Cloth looped up in this many scallops.
    Swag(u32),
    /// Tiny points of light or colour (how many, pattern).
    Stars(u32, u32),
    /// Ball of leaves (how many, pattern).
    Leaves(u32, u32),
    /// Clipped box of leaves (how many, pattern).
    LeafBox(u32, u32),
    /// Blades or fronds (how many, how far they arch over).
    Blades(u32, f32),
    /// Boulder (pattern).
    Rock(u32),
}

impl Shape {
    pub fn label(self) -> &'static str {
        match self {
            Shape::Box => "Box / flat",
            Shape::Cylinder => "Cylinder / column",
            Shape::Cone => "Cone",
            Shape::Sphere => "Sphere / rock",
            Shape::Ramp => "Ramp / wedge",
            Shape::Stairs(_) => "Stairs",
            Shape::ArchTop => "Arch top",
            Shape::Gable => "Gable / triangle",
            Shape::GableShell(_) => "Gable roof slopes",
            Shape::Hip(_) => "Hip roof",
            Shape::Bevel(..) => "Bevelled block",
            Shape::Arc(..) => "Curved block",
            Shape::ArcArch(..) => "Curved arch top",
            Shape::Helix(..) => "Spiral rail",
            Shape::Dome(_) => "Dome",
            Shape::Vault(_) => "Barrel vault",
            Shape::GothicTop => "Pointed arch top",
            Shape::RoundHole => "Round window panel",
            Shape::Taper(_) => "Tapered post",
            Shape::Limb(..) => "Branch",
            Shape::Roll => "Pipe / log",
            Shape::Slant(_) => "Sloping rail",
            Shape::Drape(_) => "Pleated cloth",
            Shape::Swag(_) => "Swag",
            Shape::Stars(..) => "Stars",
            Shape::Leaves(..) => "Leaves",
            Shape::LeafBox(..) => "Clipped leaves",
            Shape::Blades(..) => "Blades / fronds",
            Shape::Rock(_) => "Rock",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Material {
    PaintedWood,
    Timber,
    Fabric,
    Metal,
    Stone,
    Foliage,
    Masking,
    Glass,
}

impl Material {
    pub fn label(self) -> &'static str {
        match self {
            Material::PaintedWood => "Painted wood",
            Material::Timber => "Natural timber",
            Material::Fabric => "Upholstery / fabric",
            Material::Metal => "Metal",
            Material::Stone => "Stone / plaster",
            Material::Foliage => "Foliage",
            Material::Masking => "Black masking",
            Material::Glass => "Glass",
        }
    }
    pub fn default_color(self) -> [u8; 3] {
        match self {
            Material::PaintedWood => [196, 186, 160],
            Material::Timber => [140, 96, 60],
            Material::Fabric => [120, 60, 70],
            Material::Metal => [150, 152, 160],
            Material::Stone => [160, 155, 145],
            Material::Foliage => [70, 120, 60],
            Material::Masking => [28, 28, 32],
            Material::Glass => [170, 205, 225],
        }
    }
    pub fn specular(self) -> f32 {
        match self {
            Material::Metal => 0.55,
            Material::Glass => 0.7,
            Material::PaintedWood => 0.15,
            Material::Timber => 0.2,
            _ => 0.03,
        }
    }
    pub const ALL: [Material; 8] = [
        Material::PaintedWood,
        Material::Timber,
        Material::Fabric,
        Material::Metal,
        Material::Stone,
        Material::Foliage,
        Material::Masking,
        Material::Glass,
    ];
}

/// One building block of a set piece, in the piece's own space (metres).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub shape: Shape,
    /// Centre of the base (x, z) and bottom (y).
    pub offset: [f32; 3],
    /// Width (x), height (y), depth (z).
    pub size: [f32; 3],
    pub rot: f32,
    /// None = the piece's main colour.
    pub color: Option<[u8; 3]>,
    pub material: Option<Material>,
    /// A hinged part (door leaf, gate, casement, lid) that swings open about one edge.
    #[serde(default)]
    pub hinge: Option<Hinge>,
    /// How solid it looks: 1 = solid, lower = see-through (gauze, scrim).
    #[serde(default = "solid", skip_serializing_if = "is_solid")]
    pub opacity: f32,
    /// How much it lights up by itself (stars, lit windows).
    #[serde(default, skip_serializing_if = "is_dark")]
    pub glow: f32,
    /// Bricks, boards, stripes…
    #[serde(default, skip_serializing_if = "TexturePattern::is_plain")]
    pub pattern: TexturePattern,
    /// How much it shines (None = the usual for its material).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shine: Option<f32>,
    /// Wallpaper: the second colour of its pattern, and how big the pattern is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paint: Option<PartPaint>,
}

/// The second colour and size of a two-colour wallpaper pattern.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartPaint {
    pub accent: [u8; 3],
    #[serde(default = "solid")]
    pub scale: f32,
}

/// A pattern painted over a surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TexturePattern {
    #[default]
    Plain,
    Brick,
    Boards,
    Stone,
    Tiles,
    Stripes,
    Checks,
    Damask,
    // Two-colour wallpapers and wall treatments (the second colour is `Part.paint`).
    DamaskPaper,
    Floral,
    Striped,
    BrickVeneer,
    Wainscot,
    Plaster,
    Peeling,
    ScenicPaint,
}

impl TexturePattern {
    pub const ALL: [(TexturePattern, &'static str); 16] = [
        (TexturePattern::Plain, "Plain"),
        (TexturePattern::Brick, "Brick"),
        (TexturePattern::Boards, "Boards"),
        (TexturePattern::Stone, "Stone blocks"),
        (TexturePattern::Tiles, "Roof tiles"),
        (TexturePattern::Stripes, "Stripes"),
        (TexturePattern::Checks, "Checks"),
        (TexturePattern::Damask, "Wallpaper"),
        (TexturePattern::DamaskPaper, "Victorian damask"),
        (TexturePattern::Floral, "Floral vintage"),
        (TexturePattern::Striped, "Striped parlour"),
        (TexturePattern::BrickVeneer, "Brick veneer"),
        (TexturePattern::Wainscot, "Wood wainscoting"),
        (TexturePattern::Plaster, "Plaster"),
        (TexturePattern::Peeling, "Peeling aged wallpaper"),
        (TexturePattern::ScenicPaint, "Solid scenic paint"),
    ];
    pub fn label(self) -> &'static str {
        TexturePattern::ALL.iter().find(|x| x.0 == self).map(|x| x.1).unwrap_or("Plain")
    }
    pub fn is_plain(&self) -> bool {
        *self == TexturePattern::Plain
    }
    /// Painted in two colours: the part's own and an accent.
    pub fn two_tone(self) -> bool {
        self as u8 >= TexturePattern::DamaskPaper as u8
    }
    /// The usual accent colour for a two-colour pattern.
    pub fn usual_accent(self) -> [u8; 3] {
        use stagecraft_objectgen::Paper as P;
        let p = match self {
            TexturePattern::DamaskPaper => P::Damask,
            TexturePattern::Floral => P::Floral,
            TexturePattern::Striped => P::Striped,
            TexturePattern::BrickVeneer => P::Brick,
            TexturePattern::Wainscot => P::Wainscot,
            TexturePattern::Plaster => P::Plaster,
            TexturePattern::Peeling => P::Peeling,
            _ => P::Paint,
        };
        p.colours().1
    }
}

/// A prop that can be switched on: a lamp that lights, a bell or telephone that rings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Practical {
    pub kind: PracticalKind,
    /// 0 = off, 1 = on.
    pub on: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PracticalKind {
    Lamp,
    Rings,
}

fn no_mirror(m: &[bool; 3]) -> bool {
    !m.iter().any(|x| *x)
}

fn solid() -> f32 {
    1.0
}
fn is_solid(x: &f32) -> bool {
    *x >= 1.0
}
fn is_dark(x: &f32) -> bool {
    *x <= 0.0
}

/// How a hinged part swings: about its left or right edge (vertical axis), or about its
/// back edge (lid / trapdoor, horizontal axis).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hinge {
    /// -1 = hinged on its left edge, +1 = right edge, 0 = back edge (lifts up like a lid).
    pub side: i8,
    /// How far it is open, in degrees (0 = shut).
    pub open_deg: f32,
    /// Swings towards the front of the piece (true) or towards the back.
    pub outwards: bool,
    /// Largest opening angle.
    pub max_deg: f32,
    /// Name shown next to its open/shut control.
    #[serde(default)]
    pub label: String,
    /// Hinge axis relative to the part's base centre (None = the edge named by `side`).
    /// Lets handles and glazing bars swing with the leaf they sit on.
    #[serde(default)]
    pub pivot: Option<[f32; 3]>,
    /// A drawer: instead of swinging it slides out this far (metres) when fully open.
    #[serde(default)]
    pub slide: f32,
}

/// What a template setting is measured in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParamKind {
    Length,
    Angle,
    Count,
    Toggle,
    /// An opening angle (door, gate, lid): shown with Open / Shut buttons.
    Swing,
}

/// One adjustable setting of a library piece (door width, number of shelves...).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Param {
    pub key: String,
    pub label: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub kind: ParamKind,
    /// Heading the setting is listed under (e.g. "Flat", "Door").
    #[serde(default)]
    pub group: String,
}

/// A library piece rebuilt from its settings whenever one changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub key: String,
    pub params: Vec<Param>,
}

impl Template {
    pub fn get(&self, key: &str) -> f32 {
        self.params.iter().find(|p| p.key == key).map(|p| p.value).unwrap_or(0.0)
    }
    pub fn on(&self, key: &str) -> bool {
        self.get(key) > 0.5
    }
    pub fn set(&mut self, key: &str, v: f32) -> bool {
        if let Some(p) = self.params.iter_mut().find(|p| p.key == key) {
            p.value = v.clamp(p.min, p.max);
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibItem {
    pub name: String,
    pub category: String,
    pub material: Material,
    pub color: [u8; 3],
    pub parts: Vec<Part>,
    #[serde(default)]
    pub template: Option<Template>,
    /// Made by Text to Object: the recipe it is rebuilt from (with the words that made it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<stagecraft_objectgen::Recipe>,
    /// Made in Build Custom Piece from ready-made parts, so it can be opened and changed again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assembly: Option<crate::assembly::Assembly>,
    /// A compound structure (porch, wheels, joints, roof) this is rebuilt from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure: Option<Box<crate::compound::StageObject>>,
    /// A roof put on top of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof: Option<crate::compound::RoofSpec>,
    /// A lamp, bell or telephone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practical: Option<Practical>,
    /// Mirrored left to right, upside down, front to back (x, y, z).
    #[serde(default, skip_serializing_if = "no_mirror")]
    pub mirror: [bool; 3],
}

impl LibItem {
    /// Bounding size (w, h, d) of all parts.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        parts_bounds(&self.parts)
    }
}

pub fn parts_bounds(parts: &[Part]) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for p in parts {
        let (s, c) = p.rot.to_radians().sin_cos();
        let hw = p.size[0] * 0.5;
        let hd = p.size[2] * 0.5;
        let corners = match p.shape {
            // A curve only reaches as far as the curve itself.
            Shape::Arc(inner, sweep) | Shape::ArcArch(inner, sweep) | Shape::Helix(inner, sweep, _) => stagecraft_objectgen::arc_outline(inner, sweep),
            _ => vec![(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        };
        for (cx, cz) in corners.into_iter().map(|(x, z)| (x * hw, z * hd)) {
            let x = p.offset[0] + cx * c + cz * s;
            let z = p.offset[2] - cx * s + cz * c;
            lo[0] = lo[0].min(x);
            hi[0] = hi[0].max(x);
            lo[2] = lo[2].min(z);
            hi[2] = hi[2].max(z);
        }
        lo[1] = lo[1].min(p.offset[1]);
        hi[1] = hi[1].max(p.offset[1] + p.size[1]);
    }
    if parts.is_empty() {
        return ([0.0; 3], [1.0; 3]);
    }
    (lo, hi)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub id: u32,
    pub name: String,
    pub category: String,
    pub parts: Vec<Part>,
    /// Natural size of the parts (w, h, d).
    pub base_size: [f32; 3],
    /// Current size (w, h, d): parts are stretched to fit.
    pub size: [f32; 3],
    /// x, elevation above whatever it stands on, z.
    pub pos: [f32; 3],
    pub rot: f32,
    pub material: Material,
    pub color: [u8; 3],
    pub visible: bool,
    pub locked: bool,
    /// Rides the revolve (position then relative to the revolve centre).
    pub on_revolve: bool,
    /// Hung from a batten (flies with it).
    pub flown_on: Option<usize>,
    /// Library settings this piece is rebuilt from (None = fixed parts).
    #[serde(default)]
    pub template: Option<Template>,
    /// Hinged to the edge of another flat: its position and turn then follow that flat.
    #[serde(default)]
    pub hinged_to: Option<HingeJoin>,
    /// Made by Text to Object: the recipe it is rebuilt from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<stagecraft_objectgen::Recipe>,
    /// Made in Build Custom Piece from ready-made parts, so it can be opened and changed again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assembly: Option<crate::assembly::Assembly>,
    /// A compound structure (porch, wheels, joints, roof) this is rebuilt from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure: Option<Box<crate::compound::StageObject>>,
    /// A roof put on top of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof: Option<crate::compound::RoofSpec>,
    /// A lamp, bell or telephone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practical: Option<Practical>,
    /// A pattern over everything in its main colour.
    #[serde(default, skip_serializing_if = "TexturePattern::is_plain")]
    pub pattern: TexturePattern,
    /// Mirrored left to right, upside down, front to back (x, y, z).
    #[serde(default, skip_serializing_if = "no_mirror")]
    pub mirror: [bool; 3],
}

/// A flat joined to the edge of another flat by hinges (book flats, folding screens, a door
/// flat hinged to a wall). The joined flat stands against that edge and folds about it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HingeJoin {
    /// Id of the flat it is hinged to.
    pub to: u32,
    /// Which edge of that flat, seen from the front: -1 = its left edge, +1 = its right edge.
    pub side: i8,
    /// Fold in degrees: 0 = straight on in line, positive = folds towards the audience,
    /// negative = folds back (180 = folded shut, face to face).
    pub angle: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageState {
    pub pieces: Vec<Piece>,
    pub battens: Vec<Batten>,
    pub lights: Vec<Light>,
    pub revolve_angle: f32,
    /// Orchestra pit lift height relative to the stage deck (0 = stage level).
    pub pit_lift: f32,
    /// Stage lift height relative to the deck.
    pub stage_lift: f32,
    /// House light level for cue mode, 0..1.
    pub house_lights: f32,
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneState {
    pub name: String,
    pub state: StageState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub app: String,
    pub version: u32,
    pub name: String,
    pub venue: Venue,
    pub scenes: Vec<SceneState>,
    pub current: usize,
    pub custom_library: Vec<LibItem>,
    pub next_id: u32,
    /// Rigging added to this venue: bars, booms, stands, trusses, winches and masking.
    #[serde(default)]
    pub rig: Vec<RigItem>,
    /// Cue list, cue cart and show-control settings.
    #[serde(default)]
    pub show: crate::show::Show,
    /// The show-control workspace: cue lists, cue carts and their settings.
    #[serde(default)]
    pub workspace: stagecraft_showcontrol::model::Workspace,
    /// Where cues move compound structures to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structure_cues: Vec<crate::compound::StructureCueState>,
}
