// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The compiled lexicon: every thing that can be named, all the words for it, and what it
//! builds. The parser, the Build Keywords guide, the manual's tables and the tests all read
//! this one list, so they can't disagree.

use crate::kinds::{Base, Style};
use crate::recipe::FinishKind;

/// Headings of the Build Keywords guide that hold things (the rest hold describing words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cat {
    Walls,
    Curved,
    Drops,
    Nature,
    Platforms,
    Stairs,
    Furniture,
}

/// One thing the generator can build.
#[derive(Debug)]
pub struct Term {
    /// All the words for it. The first is the one used in examples.
    pub words: &'static [&'static str],
    pub cat: Cat,
    pub base: Base,
    pub style: Style,
    /// What it's called in the recipe.
    pub label: &'static str,
    /// Usual width, depth and height (None = the usual for its kind).
    pub size: Option<(f32, f32, f32)>,
    pub finish: Option<(FinishKind, [u8; 3])>,
    /// How far round it goes, in degrees (0 = straight, or the usual for its kind).
    pub arc: f32,
    pub what: &'static str,
    /// A prompt to try ("" = just the first word).
    pub example: &'static str,
}

impl Term {
    /// A whole prompt that uses it.
    pub fn try_it(&self) -> String {
        if !self.example.is_empty() {
            return self.example.to_string();
        }
        let w = self.words[0];
        let many = matches!(w, "stairs" | "grass" | "reeds" | "flowers" | "spiral stairs" | "curved stairs" | "tall grass" | "hanging foliage" | "foliage" | "shelving");
        let an = w.starts_with(['a', 'e', 'i', 'o']);
        format!("{}{w}", if many { "" } else if an { "an " } else { "a " })
    }
}

type Size = (f32, f32, f32);
type Fin = (FinishKind, [u8; 3]);

const fn t(cat: Cat, words: &'static [&'static str], base: Base, label: &'static str, what: &'static str) -> Term {
    Term { words, cat, base, style: Style::Plain, label, size: None, finish: None, arc: 0.0, what, example: "" }
}
impl Term {
    const fn s(mut self, s: Style) -> Term {
        self.style = s;
        self
    }
    const fn z(mut self, w: f32, d: f32, h: f32) -> Term {
        let s: Size = (w, d, h);
        self.size = Some(s);
        self
    }
    const fn f(mut self, k: FinishKind, c: [u8; 3]) -> Term {
        let f: Fin = (k, c);
        self.finish = Some(f);
        self
    }
    const fn a(mut self, deg: f32) -> Term {
        self.arc = deg;
        self
    }
    const fn e(mut self, e: &'static str) -> Term {
        self.example = e;
        self
    }
}

use Base as B;
use Cat::*;
use FinishKind as F;
use Style as S;

pub static TERMS: &[Term] = &[
    // ------------------------------------------------------------ walls and flats
    t(Walls, &["box", "cuboid"], B::Box, "Box", "A box, solid or hollow").e("a box 1m x 2m x 1m"),
    t(Walls, &["cube"], B::Box, "Cube", "A box the same size every way").e("a cube 1m"),
    t(Walls, &["block", "rehearsal block"], B::Box, "Block", "A plain block").z(0.6, 0.6, 0.45),
    t(Walls, &["wall", "partition"], B::Wall, "Wall", "A straight wall").e("a wall 4m x 3m"),
    t(Walls, &["flat", "hard flat", "hollywood flat", "broadway flat", "panel"], B::Wall, "Flat", "A scenic flat").z(1.2, 0.08, 2.4).e("a flat 1.2m x 2.4m"),
    t(Walls, &["soft flat", "french flat"], B::Wall, "Soft flat", "A canvas-covered flat").z(1.2, 0.05, 2.4).f(F::Canvas, [214, 202, 176]),
    t(Walls, &["book flat", "two fold", "hinged flat", "twofold"], B::Wall, "Book flat", "Two flats hinged down the middle, standing on their own").s(S::BookFlat).z(2.4, 0.06, 2.4),
    t(Walls, &["facade", "house front", "building front"], B::Wall, "Facade", "The front of a building, with a door and windows").s(S::Facade).z(5.0, 0.12, 3.6).f(F::Plaster, [218, 206, 182]),
    t(Walls, &["room", "box set", "enclosure"], B::Box, "Room", "Three walls, open to the audience").z(4.0, 3.0, 2.6).e("a room 5m x 4m x 3m"),
    t(Walls, &["house"], B::Box, "House", "A building with a door and a roof").z(2.4, 2.4, 2.2),
    t(Walls, &["cabin", "cottage", "barn"], B::Box, "Cottage", "A wooden building with a door and a roof").z(2.4, 2.4, 2.2).f(F::Timber, [140, 96, 60]),
    t(Walls, &["shed", "hut"], B::Box, "Shed", "A small building").z(2.0, 1.6, 2.2),
    t(Walls, &["booth", "kiosk"], B::Box, "Booth", "A little building for one").z(1.2, 1.0, 2.2),
    t(Walls, &["tower"], B::Box, "Tower", "A tall square tower").z(1.5, 1.5, 4.0),
    // ------------------------------------------------------------ curved pieces
    t(Curved, &["curved wall", "arc wall", "round wall"], B::CurvedWall, "Curved wall", "A wall bent round (90 degrees unless you say)").a(90.0).e("a curved wall 4m wide 3m tall with a 90 degree arc"),
    t(Curved, &["curved flat"], B::CurvedWall, "Curved flat", "A flat bent round").z(2.4, 0.06, 2.4).a(60.0),
    t(Curved, &["serpentine wall", "s curve", "serpentine", "s curve wall", "wavy wall"], B::SCurve, "Serpentine wall", "A wall that curves one way then the other").e("a serpentine wall 5m wide 2.5m tall"),
    t(Curved, &["bay", "bay wall"], B::CurvedWall, "Bay", "A wall bulging towards the audience").s(S::Bay).z(2.6, 0.1, 2.7).a(140.0).e("a bay 2.6m wide with a window"),
    t(Curved, &["alcove", "niche"], B::CurvedWall, "Alcove", "A round recess").z(1.8, 0.1, 2.6).a(180.0),
    t(Curved, &["apse"], B::CurvedWall, "Apse", "A round recess with half a dome over it").s(S::Apse).z(3.0, 0.12, 3.6).a(180.0).f(F::Stone, [176, 170, 158]),
    t(Curved, &["cylinder", "drum"], B::Cylinder, "Cylinder", "A round block").e("a cylinder 60cm x 1m"),
    t(Curved, &["turret", "round tower"], B::Cylinder, "Round tower", "A round tower").z(1.5, 1.5, 3.0).f(F::Stone, [160, 155, 145]).e("a turret 1.5m diameter 3m tall with a cone roof"),
    t(Curved, &["rotunda"], B::Rotunda, "Rotunda", "A ring of columns under a dome"),
    t(Curved, &["curved platform", "curved riser", "curved rostrum", "curved dais"], B::CurvedPlatform, "Curved platform", "A platform bent round").a(90.0).e("a curved platform 4m wide 1.2m deep 30cm high"),
    t(Curved, &["revolve", "turntable", "revolving stage"], B::Disc, "Revolve", "A round turntable").s(S::Revolve).z(4.0, 4.0, 0.15).e("a revolve 4m diameter"),
    t(Curved, &["disc", "disk", "round platform"], B::Disc, "Disc", "A low round platform").e("a disc 3m diameter 20cm high"),
    t(Curved, &["ring"], B::Ring, "Ring", "A round platform with a hole in it"),
    t(Curved, &["curved stairs", "winding stairs", "curved staircase", "curved steps", "winding staircase"], B::CurvedStairs, "Curved stairs", "Stairs that turn as they climb").a(90.0).e("curved stairs 1m wide 1.2m high"),
    t(Curved, &["spiral stairs", "spiral staircase"], B::SpiralStairs, "Spiral stairs", "Stairs round a centre pole").e("spiral stairs 2m diameter 3m high"),
    t(Curved, &["barrel vault", "vault"], B::Vault, "Barrel vault", "A tunnel with a round top"),
    t(Curved, &["vaulted ceiling"], B::Vault, "Vaulted ceiling", "A round ceiling, hung overhead").s(S::Round).z(4.0, 3.0, 1.2).f(F::Plaster, [224, 216, 200]),
    t(Curved, &["dome"], B::Dome, "Dome", "Half a ball").e("a dome 3m diameter"),
    t(Curved, &["cupola"], B::Dome, "Cupola", "A small dome on little columns").s(S::Cupola).z(1.4, 1.4, 2.0),
    t(Curved, &["rounded arch", "round arch"], B::Arch, "Round arch", "An arch with a round top").s(S::Round),
    t(Curved, &["elliptical arch", "flattened arch"], B::Arch, "Elliptical arch", "A wide arch with a low curve").s(S::Ellipse).z(3.0, 0.3, 2.6),
    t(Curved, &["curved truss", "arched truss"], B::Truss, "Curved truss", "Lighting truss bent round").a(60.0),
    t(Curved, &["cone"], B::Cone, "Cone", "A cone").e("a cone 80cm x 1.2m"),
    t(Curved, &["ball", "sphere", "globe"], B::Sphere, "Ball", "A ball").e("a ball 60cm"),
    // ------------------------------------------------------------ backdrops and curtains
    t(Drops, &["backdrop", "drop", "backcloth"], B::Backdrop, "Backdrop", "A hung cloth").e("a backdrop 8m x 5m"),
    t(Drops, &["painted drop", "painted backdrop", "landscape backdrop"], B::Backdrop, "Painted drop", "A painted cloth of hills under a sky").s(S::Landscape),
    t(Drops, &["sky drop", "sky backdrop"], B::Backdrop, "Sky drop", "A painted sky").s(S::Sky),
    t(Drops, &["forest backdrop", "forest drop", "woodland backdrop"], B::Backdrop, "Forest backdrop", "A painted wood").s(S::Forest),
    t(Drops, &["cityscape backdrop", "city backdrop", "city drop", "cityscape", "cityscape drop"], B::Backdrop, "Cityscape backdrop", "A city at dusk with lit windows").s(S::City),
    t(Drops, &["star drop", "led star drop", "star cloth", "starcloth"], B::Backdrop, "Star drop", "A black cloth of tiny lights").s(S::Stars).f(F::Velour, [16, 17, 26]),
    t(Drops, &["scrim", "sharkstooth scrim", "gauze", "sharks tooth scrim"], B::Backdrop, "Scrim", "A see-through cloth").s(S::Scrim).f(F::Canvas, [206, 208, 212]),
    t(Drops, &["cyclorama", "cyc", "cyclorama backdrop"], B::Cyc, "Cyclorama", "A seamless pale cloth for lighting").e("a cyclorama 9m x 5m"),
    t(Drops, &["curved cyc", "wrap around cyc", "curved cyclorama", "wrap around cyclorama", "curved cyclorama backdrop", "curved backdrop"], B::Cyc, "Curved cyclorama", "A cyclorama that wraps round the stage").a(120.0).e("a curved cyclorama 8m wide 5m tall"),
    t(Drops, &["curtain", "drape", "pleated curtain", "house curtain", "drapes"], B::Curtain, "Curtain", "A pleated curtain").e("a pleated red velour curtain 6m wide 4.5m tall"),
    t(Drops, &["traveler", "traveller", "tab", "traveler curtain"], B::Curtain, "Traveler", "A curtain in two halves that draw apart").s(S::Traveler).z(6.0, 0.25, 4.0),
    t(Drops, &["leg", "masking leg", "leg drop"], B::Curtain, "Leg", "A tall narrow masking curtain").s(S::Leg).z(1.6, 0.2, 5.0).f(F::Velour, [26, 26, 30]),
    t(Drops, &["tormentor"], B::Wall, "Tormentor", "A hard black masking flat just behind the arch").z(1.2, 0.08, 5.0).f(F::Velour, [30, 30, 34]),
    t(Drops, &["border", "masking border"], B::Border, "Border", "A short curtain hung overhead to hide the lights").f(F::Velour, [26, 26, 30]),
    t(Drops, &["teaser"], B::Border, "Teaser", "The border nearest the audience").z(10.0, 0.2, 1.4).f(F::Velour, [26, 26, 30]),
    t(Drops, &["valance", "pelmet"], B::Border, "Valance", "A short gathered curtain across the top").s(S::Valance).z(8.0, 0.25, 0.9),
    t(Drops, &["swag"], B::Border, "Swag", "Cloth looped up in scallops").s(S::Swag).z(6.0, 0.35, 1.2),
    t(Drops, &["batten", "pipe"], B::Batten, "Batten", "A pipe hung overhead"),
    // ------------------------------------------------------------ foliage and nature
    t(Nature, &["tree", "oak tree", "maple tree", "apple tree"], B::Tree, "Tree", "A spreading tree").s(S::Oak).e("an oak tree 3.5m tall with a wide leafy canopy"),
    t(Nature, &["pine tree", "fir tree", "conifer", "christmas tree"], B::Tree, "Pine tree", "A pointed evergreen").s(S::Pine).z(1.8, 1.8, 3.8).f(F::Foliage, [44, 86, 56]),
    t(Nature, &["willow", "willow tree", "weeping willow"], B::Tree, "Willow", "A tree with trailing branches").s(S::Willow).z(3.0, 3.0, 3.6).f(F::Foliage, [112, 142, 72]),
    t(Nature, &["birch", "birch tree", "silver birch"], B::Tree, "Birch", "A slim tree with a pale trunk").s(S::Birch).z(1.6, 1.6, 4.0).f(F::Foliage, [126, 150, 70]),
    t(Nature, &["palm tree", "palm"], B::Tree, "Palm tree", "A tall trunk with a crown of fronds").s(S::Palm).z(2.6, 2.6, 4.0).f(F::Foliage, [72, 124, 58]),
    t(Nature, &["dead tree", "bare tree", "winter tree"], B::Tree, "Dead tree", "Bare branches").s(S::Dead).f(F::Bark, [96, 84, 72]),
    t(Nature, &["stump", "tree stump"], B::Stump, "Stump", "A cut tree stump"),
    t(Nature, &["log", "fallen log"], B::Log, "Log", "A fallen log").e("a log 1.6m long"),
    t(Nature, &["bush", "shrub"], B::Bush, "Bush", "A leafy bush"),
    t(Nature, &["foliage", "greenery", "shrubbery"], B::Bush, "Foliage", "A bank of greenery").z(2.4, 0.9, 1.1),
    t(Nature, &["hedge", "boxwood hedge", "privet hedge"], B::Hedge, "Hedge", "A clipped hedge").e("a hedge 2m long"),
    t(Nature, &["topiary", "boxwood"], B::Topiary, "Topiary", "A clipped ball on a stem, in a pot").f(F::Foliage, [52, 96, 54]),
    t(Nature, &["potted plant", "plant", "house plant", "pot plant"], B::PottedPlant, "Potted plant", "A plant in a pot"),
    t(Nature, &["fern"], B::Fern, "Fern", "Arching fronds"),
    t(Nature, &["grass", "lawn", "turf"], B::Grass, "Grass", "A patch of grass").f(F::Foliage, [92, 138, 62]),
    t(Nature, &["tall grass", "long grass"], B::Grass, "Tall grass", "Knee-high grass").s(S::TallGrass).z(1.4, 0.8, 0.8).f(F::Foliage, [142, 148, 78]),
    t(Nature, &["reeds", "rushes"], B::Grass, "Reeds", "Tall reeds with brown heads").s(S::Reeds).z(1.0, 0.6, 1.6).f(F::Foliage, [112, 132, 74]),
    t(Nature, &["flowers", "flower bed"], B::Flowers, "Flower bed", "Flowers in a wooden border"),
    t(Nature, &["vine", "ivy", "creepers", "creeper"], B::Vine, "Vine", "Trailing stems and leaves, for a wall or an arch").e("a brick wall 3m x 2.4m with ivy"),
    t(Nature, &["hanging foliage", "hanging plant", "garland"], B::HangingFoliage, "Hanging foliage", "Greenery trailing from overhead"),
    t(Nature, &["rock", "boulder"], B::Rock, "Rock", "A rough boulder").e("a rock 1m wide"),
    t(Nature, &["cliff", "stone outcrop", "outcrop", "rock face"], B::Cliff, "Cliff", "A stack of rough rock"),
    // ------------------------------------------------------------ platforms and wagons
    t(Platforms, &["platform", "rostrum", "rostra", "deck", "staging", "level"], B::Platform, "Platform", "A raised platform").e("a platform 2.4m x 1.2m x 0.4m"),
    t(Platforms, &["riser"], B::Platform, "Riser", "A low platform").z(2.4, 1.2, 0.2).e("a riser 2m x 1m x 20cm"),
    t(Platforms, &["stage"], B::Platform, "Stage", "A large platform").z(4.0, 3.0, 0.6).e("a stage 4m x 3m x 0.6m"),
    t(Platforms, &["dais"], B::Platform, "Dais", "A low platform for a throne").z(3.0, 2.0, 0.3),
    t(Platforms, &["plinth"], B::Column, "Plinth", "A block to stand something on").s(S::Pedestal).z(0.7, 0.7, 0.6),
    t(Platforms, &["steeldeck", "metrodeck"], B::Platform, "Steeldeck", "A deck on steel legs").s(S::Deck).z(2.44, 1.22, 0.6),
    t(Platforms, &["orchestra pit filler", "pit filler"], B::Platform, "Pit filler", "A deck to cover the orchestra pit").z(7.5, 2.5, 0.2),
    t(Platforms, &["balcony"], B::Balcony, "Balcony", "A raised gallery on posts, with a rail").e("a balcony 3m x 1.2m x 2.4m"),
    t(Platforms, &["wagon", "truck", "bandwagon"], B::Wagon, "Wagon", "A platform on wheels").e("a wagon 2.4m x 1.2m"),
    // ------------------------------------------------------------ stairs and arches
    t(Stairs, &["stairs", "stair", "staircase", "stairway"], B::Stairs, "Stairs", "A flight of stairs (with handrails over 75 cm high)").e("stairs 1m wide and 0.9m high"),
    t(Stairs, &["steps", "step", "step unit", "stair unit"], B::Stairs, "Steps", "The same; a number sets how many").e("5 steps 1m wide"),
    t(Stairs, &["ramp", "incline"], B::Ramp, "Ramp", "A slope").e("a ramp 1.2m wide 2.4m long 0.4m high"),
    t(Stairs, &["rake", "raked stage", "raked platform"], B::Ramp, "Rake", "A wide, gentle slope").z(5.0, 3.0, 0.25),
    t(Stairs, &["cheek wall"], B::Ramp, "Cheek wall", "The solid sloping side of a flight of steps").s(S::CheekWall).z(0.15, 1.4, 0.9).f(F::Stone, [160, 155, 145]),
    t(Stairs, &["balustrade", "banister", "baluster"], B::Rail, "Balustrade", "A rail on turned posts").e("a balustrade 2m long"),
    t(Stairs, &["handrail", "railing", "rail"], B::Rail, "Handrail", "A plain rail on posts").s(S::Handrail).f(F::Steel, [70, 74, 82]),
    t(Stairs, &["parapet"], B::Rail, "Parapet", "A low wall along an edge").s(S::Parapet).z(2.4, 0.3, 1.0).f(F::Stone, [160, 155, 145]),
    t(Stairs, &["arch"], B::Arch, "Arch", "An arch to walk through").s(S::Round).e("an arch 2m wide and 3m tall"),
    t(Stairs, &["archway"], B::Arch, "Archway", "An arch; in a wall, a doorway with a round top").s(S::Round).e("a wall 3m x 2.8m with an archway"),
    t(Stairs, &["gothic arch", "pointed arch"], B::Arch, "Gothic arch", "An arch with a pointed top").s(S::Gothic),
    t(Stairs, &["proscenium", "proscenium arch"], B::Arch, "Proscenium arch", "A grand frame round the stage").s(S::Grand).z(9.0, 0.5, 5.6).f(F::Painted, [110, 34, 42]),
    t(Stairs, &["frame"], B::Frame, "Frame", "An empty frame").e("a frame 1.2m x 2.2m"),
    t(Stairs, &["portal"], B::Frame, "Portal", "A tall frame to walk through").z(3.0, 0.2, 3.2),
    t(Stairs, &["picture frame"], B::Frame, "Picture frame", "A frame for a picture").z(0.8, 0.05, 1.0),
    t(Stairs, &["column", "pillar"], B::Column, "Column", "A column with a base and a top").e("a column 3m tall"),
    t(Stairs, &["pilaster"], B::Column, "Pilaster", "A flat column against a wall").s(S::Pilaster).z(0.4, 0.14, 2.6),
    t(Stairs, &["pedestal"], B::Column, "Pedestal", "A stand for a statue or vase").s(S::Pedestal).z(0.45, 0.45, 1.0),
    t(Stairs, &["post"], B::Column, "Post", "A square post").s(S::Post).z(0.12, 0.12, 2.4).f(F::Timber, [140, 96, 60]),
    t(Stairs, &["beam"], B::Beam, "Beam", "A timber beam overhead"),
    t(Stairs, &["lintel", "header"], B::Beam, "Header", "A piece across the top of an opening").z(2.0, 0.2, 0.4),
    t(Stairs, &["truss"], B::Truss, "Truss", "A lighting truss"),
    // ------------------------------------------------------------ furniture and props
    t(Furniture, &["table"], B::Table, "Table", "A table with four legs").e("a table 1.4m x 80cm x 75cm"),
    t(Furniture, &["round table"], B::Table, "Round table", "A round table").s(S::Round).z(1.1, 1.1, 0.75),
    t(Furniture, &["desk", "writing desk"], B::Desk, "Desk", "A desk with drawers"),
    t(Furniture, &["workbench"], B::Table, "Workbench", "A heavy bench to work at").s(S::Workbench).z(1.8, 0.7, 0.9),
    t(Furniture, &["counter", "shop counter"], B::Counter, "Counter", "A shop counter"),
    t(Furniture, &["bar"], B::Counter, "Bar", "A bar with a foot rail").s(S::Bar).z(2.4, 0.6, 1.1).f(F::Timber, [104, 66, 42]),
    t(Furniture, &["curved bar", "curved counter"], B::Counter, "Curved bar", "A bar bent round").s(S::Bar).z(3.0, 0.6, 1.1).f(F::Timber, [104, 66, 42]).a(120.0),
    t(Furniture, &["chair", "dining chair"], B::Chair, "Chair", "A chair"),
    t(Furniture, &["armchair"], B::Chair, "Armchair", "An upholstered armchair").s(S::Armchair).z(0.85, 0.85, 0.9).f(F::Fabric, [96, 84, 118]),
    t(Furniture, &["stool", "bar stool"], B::Chair, "Stool", "A stool").s(S::Stool).z(0.36, 0.36, 0.65),
    t(Furniture, &["bench"], B::Counter, "Bench", "A bench to sit on").s(S::Bench).z(1.5, 0.4, 0.45),
    t(Furniture, &["curved bench"], B::Counter, "Curved bench", "A bench bent round").s(S::Bench).z(2.6, 0.4, 0.45).a(120.0),
    t(Furniture, &["pew"], B::Sofa, "Pew", "A church pew").s(S::Pew).z(2.2, 0.55, 0.95).f(F::Timber, [112, 74, 46]),
    t(Furniture, &["sofa", "couch", "settee"], B::Sofa, "Sofa", "A sofa"),
    t(Furniture, &["bed"], B::Bed, "Bed", "A bed with a headboard"),
    t(Furniture, &["bookshelf", "bookcase", "shelving", "shelves"], B::Shelves, "Bookshelf", "Shelves of books"),
    t(Furniture, &["cabinet", "cupboard", "dresser"], B::Cabinet, "Cabinet", "A cupboard with doors that open"),
    t(Furniture, &["wardrobe"], B::Cabinet, "Wardrobe", "A tall cupboard").s(S::Wardrobe).z(1.2, 0.6, 2.0),
    t(Furniture, &["crate"], B::Crate, "Crate", "A wooden crate").e("a crate 60cm"),
    t(Furniture, &["barrel", "cask", "keg"], B::Barrel, "Barrel", "A barrel with iron hoops"),
    t(Furniture, &["chest", "treasure chest"], B::Chest, "Chest", "A chest with a lid that opens"),
];

/// The number of the term with this name.
pub fn find(word: &str) -> Option<usize> {
    TERMS.iter().position(|t| t.words.contains(&word))
}

/// The longest term starting at the first of these words: its number and how many words it
/// used. Words may be plural ("oak trees").
pub fn longest(words: &[&str]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for (i, t) in TERMS.iter().enumerate() {
        for w in t.words {
            let n = w.split(' ').count();
            if n > words.len() || best.map(|b| b.1 >= n).unwrap_or(false) {
                continue;
            }
            let hit = w.split(' ').zip(words).enumerate().all(|(k, (a, b))| {
                let last = k + 1 == n;
                a == *b || (last && (b.strip_suffix('s') == Some(a) || b.strip_suffix("es") == Some(a) || (a.ends_with('y') && b.strip_suffix("ies") == a.strip_suffix('y')) || (a.ends_with('f') && b.strip_suffix("ves") == a.strip_suffix('f'))))
            });
            if hit {
                best = Some((i, n));
            }
        }
    }
    best
}
