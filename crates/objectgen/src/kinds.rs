// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The kinds of thing that can be built, and their varieties.

use crate::recipe::{Finish, FinishKind};
use serde::{Deserialize, Serialize};

/// Each of these has its own parametric builder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    Box,
    Wall,
    Platform,
    Stairs,
    Ramp,
    Cylinder,
    Cone,
    Sphere,
    Column,
    Arch,
    Table,
    Crate,
    Frame,
    // Curves
    CurvedWall,
    SCurve,
    CurvedPlatform,
    Disc,
    Ring,
    CurvedStairs,
    SpiralStairs,
    Vault,
    Dome,
    Rotunda,
    Truss,
    Beam,
    // Soft goods
    Backdrop,
    Cyc,
    Curtain,
    Border,
    Batten,
    // Nature
    Tree,
    Stump,
    Log,
    Bush,
    Hedge,
    Topiary,
    PottedPlant,
    Fern,
    Grass,
    Flowers,
    Vine,
    HangingFoliage,
    Rock,
    Cliff,
    // Levels and rails
    Wagon,
    Balcony,
    Rail,
    // Furniture
    Desk,
    Counter,
    Chair,
    Sofa,
    Bed,
    Shelves,
    Cabinet,
    Barrel,
    Chest,
    /// A grand piano: keys stage right, lid opening to the audience.
    Piano,
    // Named architecture (the scenic module), by name: free-standing, thin or round
    Scenic,
    ScenicFlat,
    ScenicRound,
}

/// Where an object belongs in the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tag {
    Architecture,
    Curved,
    SoftGoods,
    Nature,
    Levels,
    Furniture,
}

impl Tag {
    pub const ALL: [Tag; 6] = [Tag::Architecture, Tag::Curved, Tag::SoftGoods, Tag::Nature, Tag::Levels, Tag::Furniture];
    pub fn label(self) -> &'static str {
        match self {
            Tag::Architecture => "Architecture",
            Tag::Curved => "Curved Pieces",
            Tag::SoftGoods => "Backdrops & Soft Goods",
            Tag::Nature => "Foliage & Nature",
            Tag::Levels => "Platforms & Stairs",
            Tag::Furniture => "Furniture",
        }
    }
}

impl Base {
    /// Shapes offered by "Add a part" and the recipe's lists.
    pub const ALL: [Base; 57] = [
        Base::Box,
        Base::Wall,
        Base::Arch,
        Base::Frame,
        Base::Column,
        Base::Beam,
        Base::Truss,
        Base::Cylinder,
        Base::Cone,
        Base::Sphere,
        Base::CurvedWall,
        Base::SCurve,
        Base::Disc,
        Base::Ring,
        Base::Dome,
        Base::Vault,
        Base::Rotunda,
        Base::CurvedPlatform,
        Base::CurvedStairs,
        Base::SpiralStairs,
        Base::Platform,
        Base::Wagon,
        Base::Balcony,
        Base::Stairs,
        Base::Ramp,
        Base::Rail,
        Base::Backdrop,
        Base::Cyc,
        Base::Curtain,
        Base::Border,
        Base::Batten,
        Base::Tree,
        Base::Bush,
        Base::Hedge,
        Base::Topiary,
        Base::PottedPlant,
        Base::Fern,
        Base::Grass,
        Base::Flowers,
        Base::Vine,
        Base::HangingFoliage,
        Base::Stump,
        Base::Log,
        Base::Rock,
        Base::Cliff,
        Base::Table,
        Base::Desk,
        Base::Counter,
        Base::Chair,
        Base::Sofa,
        Base::Bed,
        Base::Shelves,
        Base::Cabinet,
        Base::Crate,
        Base::Barrel,
        Base::Chest,
        Base::Piano,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Base::Box => "Box",
            Base::Wall => "Wall",
            Base::Platform => "Platform",
            Base::Stairs => "Stairs",
            Base::Ramp => "Ramp",
            Base::Cylinder => "Cylinder",
            Base::Cone => "Cone",
            Base::Sphere => "Ball",
            Base::Column => "Column",
            Base::Arch => "Arch",
            Base::Table => "Table",
            Base::Crate => "Crate",
            Base::Frame => "Frame",
            Base::CurvedWall => "Curved wall",
            Base::SCurve => "Serpentine wall",
            Base::CurvedPlatform => "Curved platform",
            Base::Disc => "Disc",
            Base::Ring => "Ring",
            Base::CurvedStairs => "Curved stairs",
            Base::SpiralStairs => "Spiral stairs",
            Base::Vault => "Barrel vault",
            Base::Dome => "Dome",
            Base::Rotunda => "Rotunda",
            Base::Truss => "Truss",
            Base::Beam => "Beam",
            Base::Backdrop => "Backdrop",
            Base::Cyc => "Cyclorama",
            Base::Curtain => "Curtain",
            Base::Border => "Border",
            Base::Batten => "Batten",
            Base::Tree => "Tree",
            Base::Stump => "Stump",
            Base::Log => "Log",
            Base::Bush => "Bush",
            Base::Hedge => "Hedge",
            Base::Topiary => "Topiary",
            Base::PottedPlant => "Potted plant",
            Base::Fern => "Fern",
            Base::Grass => "Grass",
            Base::Flowers => "Flowers",
            Base::Vine => "Vine",
            Base::HangingFoliage => "Hanging foliage",
            Base::Rock => "Rock",
            Base::Cliff => "Cliff",
            Base::Wagon => "Wagon",
            Base::Balcony => "Balcony",
            Base::Rail => "Balustrade",
            Base::Desk => "Desk",
            Base::Counter => "Counter",
            Base::Chair => "Chair",
            Base::Sofa => "Sofa",
            Base::Bed => "Bed",
            Base::Shelves => "Bookshelf",
            Base::Cabinet => "Cabinet",
            Base::Barrel => "Barrel",
            Base::Chest => "Chest",
            Base::Piano => "Grand piano",
            Base::Scenic | Base::ScenicFlat | Base::ScenicRound => "Architecture",
        }
    }
    pub fn tag(self) -> Tag {
        use Base::*;
        match self {
            CurvedWall | SCurve | CurvedPlatform | Disc | Ring | CurvedStairs | SpiralStairs | Vault | Dome | Rotunda | Cylinder | Cone | Sphere => Tag::Curved,
            Backdrop | Cyc | Curtain | Border | Batten => Tag::SoftGoods,
            Tree | Stump | Log | Bush | Hedge | Topiary | PottedPlant | Fern | Grass | Flowers | Vine | HangingFoliage | Rock | Cliff => Tag::Nature,
            Platform | Stairs | Ramp | Wagon | Balcony | Rail => Tag::Levels,
            Table | Crate | Desk | Counter | Chair | Sofa | Bed | Shelves | Cabinet | Barrel | Chest | Piano => Tag::Furniture,
            Box | Wall | Column | Arch | Frame | Truss | Beam | Scenic | ScenicFlat | ScenicRound => Tag::Architecture,
        }
    }
    /// Has walls that doors and windows can be cut into.
    pub fn has_walls(self) -> bool {
        matches!(self, Base::Box | Base::Wall | Base::CurvedWall)
    }
    /// A single wall: openings are cut in its front.
    pub fn is_wall(self) -> bool {
        matches!(self, Base::Wall | Base::CurvedWall)
    }
    /// As deep as it is wide.
    pub fn is_round(self) -> bool {
        use Base::*;
        matches!(self, Cylinder | Cone | Sphere | Column | Disc | Ring | Dome | Rotunda | SpiralStairs | Tree | Stump | Topiary | PottedPlant | Fern | Barrel | ScenicRound)
    }
    /// Named architecture: what it is comes from its name.
    pub fn is_named(self) -> bool {
        matches!(self, Base::Scenic | Base::ScenicFlat | Base::ScenicRound)
    }
    /// Two sizes are width x height.
    pub fn is_thin(self) -> bool {
        use Base::*;
        matches!(self, Wall | Arch | Frame | CurvedWall | SCurve | Backdrop | Cyc | Curtain | Border | Vine | HangingFoliage | Rail | Hedge | Shelves | Cabinet | ScenicFlat)
    }
    /// One size is how tall it is.
    pub fn is_tall(self) -> bool {
        use Base::*;
        matches!(self, Column | Cylinder | Cone | Stairs | CurvedStairs | SpiralStairs | Tree | Topiary | PottedPlant | Fern | Rotunda | Balcony | Barrel | ScenicRound)
    }
    /// Grows in proportion when only one size is given.
    pub fn keeps_shape(self) -> bool {
        use Base::*;
        matches!(self, Tree | Stump | Topiary | PottedPlant | Fern | Rock | Bush | Barrel)
    }
    /// Can carry a roof.
    pub fn takes_roof(self) -> bool {
        use Base::*;
        matches!(self, Box | Wall | Cylinder | Column | Arch | Frame | Crate | CurvedWall)
    }
    /// Can be bent round: an arc angle means something.
    pub fn bends(self) -> bool {
        use Base::*;
        matches!(self, CurvedWall | SCurve | CurvedPlatform | CurvedStairs | SpiralStairs | Cyc | Counter | Truss | Backdrop)
    }
    /// Steps and slopes lead up to whatever they are next to.
    pub fn leads(self) -> bool {
        matches!(self, Base::Stairs | Base::Ramp)
    }
    /// Stairs that go round.
    pub fn leads_round(self) -> bool {
        matches!(self, Base::CurvedStairs | Base::SpiralStairs)
    }
    /// The straight or curved version of the same thing.
    pub fn curved(self) -> Base {
        match self {
            Base::Wall => Base::CurvedWall,
            Base::Platform => Base::CurvedPlatform,
            Base::Stairs => Base::CurvedStairs,
            Base::Backdrop => Base::Cyc,
            b => b,
        }
    }
    /// How far round it goes unless told otherwise (degrees).
    pub fn usual_arc(self) -> f32 {
        match self {
            Base::CurvedWall | Base::CurvedPlatform | Base::CurvedStairs | Base::SCurve => 90.0,
            Base::SpiralStairs => 360.0,
            Base::Cyc | Base::Counter | Base::Backdrop => 120.0,
            Base::Truss => 60.0,
            _ => 0.0,
        }
    }
}

/// Varieties of the same thing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    Plain,
    // Trees
    Oak,
    Pine,
    Willow,
    Birch,
    Palm,
    Dead,
    // Backdrops
    Landscape,
    Sky,
    Forest,
    City,
    Stars,
    Scrim,
    // Curtains and borders
    Leg,
    Traveler,
    Valance,
    Swag,
    // Arches and columns
    Round,
    Gothic,
    Ellipse,
    Grand,
    Pilaster,
    Pedestal,
    Post,
    // Walls
    BookFlat,
    /// A flat hinged on one edge, that swings open like a door.
    HingedFlat,
    /// Two flats hinged on their outside edges, meeting in the middle.
    BiParting,
    Facade,
    Bay,
    Apse,
    // Curves
    Revolve,
    Cupola,
    // Levels and rails
    Deck,
    Parapet,
    Handrail,
    CheekWall,
    // Plants
    TallGrass,
    Reeds,
    // Furniture
    Workbench,
    Bar,
    Bench,
    Pew,
    Stool,
    Armchair,
    Wardrobe,
}

impl Style {
    pub fn label(self) -> &'static str {
        match self {
            Style::Plain => "Plain",
            Style::Oak => "Oak",
            Style::Pine => "Pine",
            Style::Willow => "Willow",
            Style::Birch => "Birch",
            Style::Palm => "Palm",
            Style::Dead => "Dead / bare",
            Style::Landscape => "Hills",
            Style::Sky => "Sky",
            Style::Forest => "Forest",
            Style::City => "City",
            Style::Stars => "Stars",
            Style::Scrim => "Scrim / gauze",
            Style::Leg => "Leg",
            Style::Traveler => "Draws in two halves",
            Style::Valance => "Valance",
            Style::Swag => "Swag",
            Style::Round => "Round",
            Style::Gothic => "Pointed (gothic)",
            Style::Ellipse => "Elliptical",
            Style::Grand => "Grand",
            Style::Pilaster => "Pilaster",
            Style::Pedestal => "Pedestal",
            Style::Post => "Post",
            Style::BookFlat => "Book flat",
            Style::HingedFlat => "Hinged flat",
            Style::BiParting => "Bi-parting flats",
            Style::Facade => "Facade",
            Style::Bay => "Bay",
            Style::Apse => "Apse",
            Style::Revolve => "Revolve",
            Style::Cupola => "Cupola",
            Style::Deck => "On legs",
            Style::Parapet => "Parapet",
            Style::Handrail => "Handrail",
            Style::CheekWall => "Cheek wall",
            Style::TallGrass => "Tall",
            Style::Reeds => "Reeds",
            Style::Workbench => "Workbench",
            Style::Bar => "Bar",
            Style::Bench => "Bench",
            Style::Pew => "Pew",
            Style::Stool => "Stool",
            Style::Armchair => "Armchair",
            Style::Wardrobe => "Wardrobe",
        }
    }
    /// The varieties of a thing (to pick from in the recipe).
    pub fn of(b: Base) -> &'static [Style] {
        use Style::*;
        match b {
            Base::Tree => &[Oak, Birch, Willow, Pine, Palm, Dead],
            Base::Backdrop | Base::Cyc => &[Plain, Sky, Landscape, Forest, City, Stars, Scrim],
            Base::Curtain => &[Plain, Traveler, Leg],
            Base::Border => &[Plain, Valance, Swag],
            Base::Arch => &[Round, Gothic, Ellipse, Grand],
            Base::Column => &[Plain, Pilaster, Pedestal, Post],
            Base::Grass => &[Plain, TallGrass, Reeds],
            Base::Rail => &[Plain, Handrail, Parapet],
            Base::Table => &[Plain, Round],
            Base::Chair => &[Plain, Armchair, Stool],
            Base::Counter => &[Plain, Bar, Bench],
            Base::Platform => &[Plain, Deck],
            Base::Dome => &[Plain, Cupola],
            Base::Cabinet => &[Plain, Wardrobe],
            _ => &[],
        }
    }
}

/// Usual size: width, depth, height (metres).
pub fn default_size(b: Base) -> (f32, f32, f32) {
    match b {
        Base::Box => (1.0, 1.0, 1.0),
        Base::Wall => (2.4, 0.1, 2.4),
        Base::Platform => (2.4, 1.2, 0.4),
        Base::Stairs => (1.0, 1.12, 0.72),
        Base::Ramp => (1.2, 2.4, 0.4),
        Base::Cylinder => (0.6, 0.6, 1.0),
        Base::Cone => (0.8, 0.8, 1.2),
        Base::Sphere => (0.6, 0.6, 0.6),
        Base::Column => (0.4, 0.4, 2.6),
        Base::Arch => (1.8, 0.3, 2.6),
        Base::Table => (1.4, 0.8, 0.75),
        Base::Crate => (0.6, 0.6, 0.6),
        Base::Frame => (1.2, 0.1, 2.2),
        Base::CurvedWall => (3.6, 0.1, 2.7),
        Base::SCurve => (5.0, 0.1, 2.7),
        Base::CurvedPlatform => (4.0, 1.2, 0.3),
        Base::Disc => (3.0, 3.0, 0.2),
        Base::Ring => (3.0, 3.0, 0.2),
        Base::CurvedStairs => (1.0, 2.6, 1.08),
        Base::SpiralStairs => (1.8, 1.8, 2.7),
        Base::Vault => (3.0, 3.0, 3.0),
        Base::Dome => (3.0, 3.0, 1.5),
        Base::Rotunda => (3.6, 3.6, 4.2),
        Base::Truss => (6.0, 0.3, 0.3),
        Base::Beam => (3.0, 0.25, 0.25),
        Base::Backdrop => (8.0, 0.06, 5.0),
        Base::Cyc => (9.0, 0.06, 5.0),
        Base::Curtain => (4.0, 0.25, 4.0),
        Base::Border => (8.0, 0.2, 1.2),
        Base::Batten => (8.0, 0.05, 0.05),
        Base::Tree => (2.4, 2.4, 3.6),
        Base::Stump => (0.6, 0.6, 0.45),
        Base::Log => (1.6, 0.35, 0.35),
        Base::Bush => (1.2, 1.0, 1.0),
        Base::Hedge => (2.0, 0.5, 1.2),
        Base::Topiary => (0.6, 0.6, 1.6),
        Base::PottedPlant => (0.6, 0.6, 1.1),
        Base::Fern => (0.9, 0.9, 0.6),
        Base::Grass => (1.2, 1.2, 0.25),
        Base::Flowers => (1.4, 0.6, 0.45),
        Base::Vine => (1.4, 0.14, 2.4),
        Base::HangingFoliage => (2.4, 0.4, 1.2),
        Base::Rock => (1.0, 0.8, 0.7),
        Base::Cliff => (3.0, 1.4, 2.4),
        Base::Wagon => (2.4, 1.2, 0.25),
        Base::Balcony => (3.0, 1.2, 2.4),
        Base::Rail => (2.4, 0.12, 1.0),
        Base::Desk => (1.4, 0.7, 0.76),
        Base::Counter => (2.0, 0.6, 1.05),
        Base::Chair => (0.45, 0.48, 0.92),
        Base::Sofa => (1.9, 0.85, 0.85),
        Base::Bed => (1.5, 2.0, 1.0),
        Base::Shelves => (1.0, 0.32, 2.0),
        Base::Cabinet => (1.0, 0.45, 1.1),
        Base::Barrel => (0.6, 0.6, 0.9),
        Base::Chest => (0.9, 0.5, 0.55),
        Base::Piano => (1.8, 1.5, 1.0),
        Base::Scenic | Base::ScenicRound => (1.0, 1.0, 1.0),
        Base::ScenicFlat => (2.4, 0.2, 2.4),
    }
}

pub fn default_finish(b: Base) -> Finish {
    let f = |kind, color| Finish { kind, color };
    match b {
        Base::Platform | Base::CurvedPlatform | Base::Wagon | Base::Disc | Base::Ring | Base::Balcony => f(FinishKind::Painted, [84, 86, 92]),
        Base::Stairs | Base::Ramp | Base::Table | Base::Crate | Base::Frame | Base::CurvedStairs | Base::SpiralStairs | Base::Beam | Base::Rail | Base::Desk | Base::Counter | Base::Chair | Base::Bed | Base::Shelves | Base::Cabinet | Base::Barrel | Base::Chest => Finish::of(FinishKind::Wood),
        Base::Piano => Finish { kind: FinishKind::Painted, color: [18, 18, 20] },
        Base::Column | Base::Arch | Base::Vault | Base::Dome | Base::Rotunda | Base::Rock | Base::Cliff => Finish::of(FinishKind::Stone),
        Base::Truss | Base::Batten => Finish::of(FinishKind::Steel),
        Base::Backdrop => f(FinishKind::Canvas, [196, 206, 214]),
        Base::Cyc => f(FinishKind::Canvas, [226, 230, 234]),
        Base::Curtain | Base::Border => Finish::of(FinishKind::Velour),
        Base::Tree | Base::Bush | Base::Hedge | Base::Topiary | Base::PottedPlant | Base::Fern | Base::Grass | Base::Flowers | Base::Vine | Base::HangingFoliage => Finish::of(FinishKind::Foliage),
        Base::Stump | Base::Log => Finish::of(FinishKind::Bark),
        Base::Sofa => Finish::of(FinishKind::Fabric),
        _ => Finish::of(FinishKind::Painted),
    }
}
