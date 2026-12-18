// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The compiled lexicon: every thing that can be named, all the words for it, and what it
//! builds. The parser, the Build Keywords guide, the manual's tables and the tests all read
//! this one list, so they can't disagree.

use crate::kinds::{Base, Style};
use crate::recipe::{FinishKind, Place};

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
    Arches,
    Doors,
    Roofs,
    Details,
}

impl Cat {
    /// In the order of the Build Custom Piece catalogue.
    pub const ALL: [Cat; 11] = [Cat::Stairs, Cat::Arches, Cat::Walls, Cat::Doors, Cat::Roofs, Cat::Details, Cat::Curved, Cat::Platforms, Cat::Furniture, Cat::Nature, Cat::Drops];
    pub fn label(self) -> &'static str {
        match self {
            Cat::Walls => "Walls & flats",
            Cat::Curved => "Curves",
            Cat::Drops => "Curtains & drops",
            Cat::Nature => "Plants & rocks",
            Cat::Platforms => "Platforms & bridges",
            Cat::Stairs => "Stairs & ladders",
            Cat::Furniture => "Furniture",
            Cat::Arches => "Arches & columns",
            Cat::Doors => "Doors & windows",
            Cat::Roofs => "Roofs & buildings",
            Cat::Details => "Fences & features",
        }
    }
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
    /// Where it goes when added to something else (None = the usual for its kind).
    pub place: Option<Place>,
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
    Term { words, cat, base, style: Style::Plain, label, size: None, finish: None, arc: 0.0, place: None, what, example: "" }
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
    const fn p(mut self, p: Place) -> Term {
        self.place = Some(p);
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
    t(Walls, &["bi parting flats", "biparting flats", "bi parting flat", "double flat doors", "double flats", "french flats", "swinging flats", "flat doors", "reveal shutters"], B::Wall, "Bi-parting flats", "Two flats hinged at the sides that meet in the middle like doors").s(S::BiParting).z(2.4, 0.06, 2.4).e("bi-parting flats 2.4m wide 2.4m tall opening outward"),
    t(Walls, &["soft flat", "french flat"], B::Wall, "Soft flat", "A canvas-covered flat").z(1.2, 0.05, 2.4).f(F::Canvas, [214, 202, 176]),
    t(Walls, &["book flat", "hinged book flat", "two fold", "twofold"], B::Wall, "Book flat", "Two flats hinged down the middle that fold open and shut").s(S::BookFlat).z(2.4, 0.06, 2.4).e("hinged book flat 2.4m wide 3m tall with wainscoting and climbing ivy"),
    t(Walls, &["hinged flat", "opening flat", "swinging flat", "swing flat"], B::Wall, "Hinged flat", "A flat hinged on one edge that opens like a door").s(S::HingedFlat).z(1.2, 0.06, 2.4).e("a hinged flat 1.2m x 2.4m hinged on the left opening outward"),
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
    t(Furniture, &["baby grand piano", "baby grand"], B::Piano, "Baby grand piano", "A 5 ft (1.52 m) grand piano with its bench; lid open, at half stick or closed").z(1.52, 1.47, 1.0).e("a baby grand piano with the lid at half stick"),
    t(Furniture, &["concert grand piano", "concert grand"], B::Piano, "Concert grand piano", "A 9 ft (2.74 m) grand piano with its bench").z(2.74, 1.57, 1.0).e("a concert grand piano with the lid open"),
    t(Furniture, &["grand piano", "piano"], B::Piano, "Grand piano", "A 6 ft (1.8 m) grand piano with its bench").z(1.8, 1.5, 1.0).e("a white grand piano with the lid closed and no bench"),
    t(Furniture, &["bed"], B::Bed, "Bed", "A bed with a headboard"),
    t(Furniture, &["bookshelf", "bookcase", "shelving", "shelves"], B::Shelves, "Bookshelf", "Shelves of books"),
    t(Furniture, &["cabinet", "cupboard", "dresser"], B::Cabinet, "Cabinet", "A cupboard with doors that open"),
    t(Furniture, &["wardrobe"], B::Cabinet, "Wardrobe", "A tall cupboard").s(S::Wardrobe).z(1.2, 0.6, 2.0),
    t(Furniture, &["crate"], B::Crate, "Crate", "A wooden crate").e("a crate 60cm"),
    t(Furniture, &["barrel", "cask", "keg"], B::Barrel, "Barrel", "A barrel with iron hoops"),
    t(Furniture, &["chest", "treasure chest"], B::Chest, "Chest", "A chest with a lid that opens"),
    // ------------------------------------------------------------ named architecture (scenic/)
    t(Cat::Stairs, &["l shaped stairs", "quarter turn stairs", "corner stairs"], B::Scenic, "L-shaped stairs", "Stairs that turn a corner at a landing").z(3.0, 3.0, 2.16).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["switchback stairs", "u shaped stairs", "half turn stairs", "dogleg stairs"], B::Scenic, "Switchback stairs", "Up, a landing, then back the other way").z(2.2, 3.0, 2.52).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["t shaped stairs", "split stairs", "bifurcated stairs", "imperial stairs"], B::Scenic, "T-shaped stairs", "One flight that splits left and right").z(5.0, 3.2, 2.16).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["double stairs", "double staircase"], B::Scenic, "Double stairs", "A flight from each side up to a middle landing").z(4.6, 1.2, 1.44).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["horseshoe stairs", "horseshoe staircase"], B::ScenicRound, "Horseshoe stairs", "Two curved flights meeting at the top").z(4.4, 4.4, 1.8).f(F::Stone, [176, 170, 158]),
    t(Cat::Stairs, &["grand staircase", "sweeping staircase", "ballroom stairs"], B::Scenic, "Grand staircase", "Wide stairs that flare out, with carpet and banisters").z(4.0, 3.6, 2.16).f(F::Painted, [236, 232, 224]),
    t(Cat::Stairs, &["winder stairs", "winders", "kite stairs"], B::Scenic, "Winder stairs", "Stairs that turn a corner on wedge-shaped treads").z(2.6, 2.6, 2.16).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["helical stairs", "helical staircase", "open spiral staircase"], B::ScenicRound, "Helical stairs", "A spiral with no pole in the middle").z(3.2, 3.2, 3.0).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["floating stairs", "open stairs", "cantilever stairs"], B::Scenic, "Floating stairs", "Treads with nothing between them, on one beam").z(1.1, 3.0, 1.98).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["paddle stairs", "space saver stairs", "alternating tread stairs"], B::Scenic, "Paddle stairs", "Very steep stairs, a half tread for each foot").z(0.8, 1.6, 2.4).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["stoop", "front steps", "porch steps"], B::Scenic, "Stoop", "Steps up to a front door, with iron rails").z(1.8, 1.8, 0.72).f(F::Stone, [176, 170, 158]),
    t(Cat::Stairs, &["escape stairs", "backstage stairs", "get off stairs"], B::Scenic, "Escape stairs", "Off-stage steps with rails and a top landing").z(0.9, 3.2, 1.8).f(F::Timber, [140, 96, 60]),
    t(Cat::Stairs, &["fire escape", "fire stairs"], B::Scenic, "Fire escape", "Iron balconies and ladders up a building").z(3.0, 1.2, 5.2).f(F::Steel, [58, 60, 66]),
    t(Cat::Stairs, &["ladder", "leaning ladder"], B::Scenic, "Ladder", "A ladder leaning back").z(0.5, 0.8, 3.0).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["stepladder", "step ladder"], B::Scenic, "Stepladder", "A folding ladder that stands on its own").z(0.6, 1.1, 1.8).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["ships ladder", "ship ladder", "companionway"], B::Scenic, "Ship's ladder", "A steep ladder-stair with rails").z(0.8, 1.2, 2.4).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["newel post"], B::ScenicRound, "Newel post", "The post at the foot of a banister").z(0.18, 0.18, 1.2).f(F::Wood, [156, 112, 72]),
    t(Cat::Stairs, &["spiral ramp", "helical ramp"], B::ScenicRound, "Spiral ramp", "A slope winding round a drum").z(4.0, 4.0, 2.0).f(F::Painted, [198, 188, 164]),
    t(Cat::Stairs, &["gangway", "gangplank"], B::Scenic, "Gangway", "A sloping walkway with rope rails").z(1.0, 4.0, 1.2).f(F::Wood, [156, 112, 72]),
    t(Cat::Platforms, &["bleachers", "tiered seating", "choir risers", "grandstand"], B::Scenic, "Bleachers", "Rows of steps to sit or stand on").z(4.0, 2.4, 1.2).f(F::Painted, [198, 188, 164]),
    t(Cat::Platforms, &["amphitheatre steps", "amphitheater steps"], B::Scenic, "Amphitheatre steps", "Half-round steps spreading to the audience").z(5.0, 2.5, 0.9).f(F::Stone, [176, 170, 158]),
    t(Cat::Platforms, &["ziggurat", "stepped pyramid", "step pyramid"], B::Scenic, "Ziggurat", "A pyramid of steps").z(4.0, 4.0, 2.4).f(F::Stone, [196, 172, 126]),
    t(Cat::Platforms, &["landing", "stair landing"], B::Scenic, "Landing", "A small deck on legs with a back rail").z(1.4, 1.2, 1.8).f(F::Timber, [140, 96, 60]),
    t(Cat::Platforms, &["catwalk", "walkway"], B::Scenic, "Catwalk", "A high walkway with rails both sides").z(5.0, 0.9, 2.6).f(F::Steel, [58, 60, 66]),
    t(Cat::Platforms, &["mezzanine", "gallery", "loft"], B::Scenic, "Mezzanine", "An upper floor on posts, with stairs").z(5.0, 2.4, 2.4).f(F::Timber, [140, 96, 60]),
    t(Cat::Platforms, &["footbridge", "bridge", "arched bridge"], B::Scenic, "Footbridge", "A humped bridge with rails").z(4.0, 1.2, 2.0).f(F::Timber, [140, 96, 60]),
    t(Cat::Platforms, &["drawbridge"], B::Scenic, "Drawbridge", "A plank bridge on chains under a stone gate").z(2.4, 3.0, 3.4).f(F::Stone, [176, 170, 158]),
    t(Cat::Platforms, &["jetty", "pier deck", "dock", "boardwalk"], B::Scenic, "Jetty", "A wooden landing place on posts").z(4.0, 1.6, 0.5).f(F::Timber, [140, 96, 60]),
    t(Cat::Arches, &["horseshoe arch", "moorish arch", "keyhole arch"], B::ScenicFlat, "Horseshoe arch", "A round arch that pinches in at the bottom").z(2.4, 0.4, 3.0).f(F::Plaster, [214, 176, 130]),
    t(Cat::Arches, &["ogee arch", "onion arch", "arabian arch"], B::ScenicFlat, "Ogee arch", "An S-curved arch with a pointed tip").z(2.4, 0.4, 3.0).f(F::Plaster, [226, 202, 160]),
    t(Cat::Arches, &["trefoil arch", "clover arch"], B::ScenicFlat, "Trefoil arch", "A church arch with three lobes").z(2.4, 0.4, 3.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["tudor arch"], B::ScenicFlat, "Tudor arch", "A low, wide pointed arch").z(2.4, 0.4, 3.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["segmental arch", "shallow arch", "bridge arch"], B::ScenicFlat, "Segmental arch", "A wide arch with a gentle curve").z(2.4, 0.4, 3.0).f(F::Brick, [158, 80, 62]),
    t(Cat::Arches, &["parabolic arch", "catenary arch"], B::ScenicFlat, "Parabolic arch", "A tall smooth modern arch").z(2.4, 0.4, 3.0).f(F::Painted, [236, 232, 224]),
    t(Cat::Arches, &["moon gate", "moon door", "circle doorway"], B::ScenicFlat, "Moon gate", "A round hole to walk through").z(3.0, 0.3, 2.9).f(F::Painted, [236, 232, 224]),
    t(Cat::Arches, &["torii gate", "torii", "japanese gate"], B::ScenicFlat, "Torii gate", "A red Japanese gate").z(3.4, 0.5, 3.0).f(F::Painted, [186, 52, 40]),
    t(Cat::Arches, &["triumphal arch", "roman arch", "victory arch"], B::ScenicFlat, "Triumphal arch", "A monument with one big arch and two small").z(5.0, 1.2, 4.6).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["palladian arch", "venetian arch", "serliana"], B::ScenicFlat, "Palladian arch", "A round arch with a square opening each side").z(4.4, 0.5, 3.6).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["arcade", "row of arches", "cloister"], B::ScenicFlat, "Arcade", "A row of arches").z(6.0, 0.4, 3.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["loggia", "covered gallery"], B::Scenic, "Loggia", "A row of arches with a wall and roof behind").z(6.0, 1.8, 3.0).f(F::Plaster, [224, 196, 152]),
    t(Cat::Arches, &["ruined arch", "broken arch", "ruins"], B::ScenicFlat, "Ruined arch", "A crumbling arch and fallen stones").z(3.2, 0.6, 3.4).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["trilithon", "standing stones", "stonehenge"], B::ScenicFlat, "Trilithon", "Two great stones with one across the top").z(2.8, 0.7, 3.2).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["colonnade", "row of columns"], B::ScenicFlat, "Colonnade", "A row of columns under a beam").z(6.0, 0.6, 3.4).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["doric column", "greek column", "fluted column"], B::ScenicRound, "Doric column", "A plain fluted column").z(0.5, 0.5, 3.0).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["ionic column", "scroll column"], B::ScenicRound, "Ionic column", "A column with scrolls at the top").z(0.5, 0.5, 3.0).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["corinthian column", "leafy column"], B::ScenicRound, "Corinthian column", "A column with leaves at the top").z(0.5, 0.5, 3.2).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["twisted column", "barley twist column", "solomonic column"], B::ScenicRound, "Twisted column", "A column like a corkscrew").z(0.45, 0.45, 2.8).f(F::Painted, [176, 138, 70]),
    t(Cat::Arches, &["half column", "engaged column"], B::Scenic, "Half column", "Half a round column, against a wall").z(0.5, 0.28, 2.8).f(F::Stone, [222, 218, 210]),
    t(Cat::Arches, &["broken column", "ruined column"], B::ScenicRound, "Broken column", "A snapped column and fallen stones").z(0.6, 0.6, 1.8).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["obelisk"], B::ScenicRound, "Obelisk", "A tall tapering stone with a gold tip").z(0.9, 0.9, 4.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["pier", "square column", "gatepost"], B::Scenic, "Pier", "A square stone post with a cap").z(0.6, 0.6, 2.4).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["buttress"], B::Scenic, "Buttress", "A stepped stone support against a wall").z(0.6, 1.2, 3.6).f(F::Stone, [176, 170, 158]),
    t(Cat::Arches, &["flying buttress"], B::Scenic, "Flying buttress", "A stone prop arching up to a wall").z(0.6, 3.0, 4.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Walls, &["door flat"], B::ScenicFlat, "Door flat", "A flat with a door in it").z(1.5, 0.08, 2.4).f(F::Painted, [198, 188, 164]),
    t(Cat::Walls, &["window flat"], B::ScenicFlat, "Window flat", "A flat with a window in it").z(1.5, 0.08, 2.4).f(F::Painted, [198, 188, 164]),
    t(Cat::Walls, &["arch flat", "archway flat"], B::ScenicFlat, "Arch flat", "A flat with a round-topped opening").z(1.8, 0.08, 2.4).f(F::Painted, [198, 188, 164]),
    t(Cat::Walls, &["corner wall", "return flat", "l shaped wall"], B::Scenic, "Corner wall", "Two walls meeting at a corner").z(2.4, 1.6, 2.6).f(F::Painted, [198, 188, 164]),
    t(Cat::Walls, &["jogged wall", "zigzag wall", "jog"], B::Scenic, "Jogged wall", "A wall that steps in and out").z(4.0, 0.5, 2.6).f(F::Painted, [198, 188, 164]),
    t(Cat::Walls, &["folding screen", "dressing screen", "room divider", "triptych"], B::ScenicFlat, "Folding screen", "A hinged screen that stands in a zigzag").z(2.0, 0.4, 1.8).f(F::Canvas, [196, 178, 140]),
    t(Cat::Walls, &["periaktos", "periaktoi"], B::ScenicRound, "Periaktos", "A turning piece with a picture on each side").z(1.6, 1.6, 3.0).f(F::Canvas, [226, 214, 186]),
    t(Cat::Walls, &["ground row", "cut out hills", "profile flat"], B::ScenicFlat, "Ground row", "A low cut-out of hills along the back").z(6.0, 0.06, 1.0).f(F::Painted, [78, 104, 78]),
    t(Cat::Walls, &["half wall", "knee wall", "pony wall"], B::ScenicFlat, "Half wall", "A low wall with a ledge").z(2.4, 0.14, 1.0).f(F::Plaster, [224, 216, 200]),
    t(Cat::Walls, &["library wall", "stately wall", "wood panels"], B::ScenicFlat, "Library wall", "A wall of wooden panels").z(4.0, 0.1, 2.8).f(F::Timber, [112, 72, 46]),
    t(Cat::Walls, &["tudor wall", "half timbered wall", "timber framed wall"], B::ScenicFlat, "Tudor wall", "White plaster with dark beams").z(4.0, 0.14, 2.8).f(F::Timber, [92, 60, 38]),
    t(Cat::Walls, &["drystone wall", "rubble wall", "field wall"], B::ScenicFlat, "Drystone wall", "A wall of rough stones").z(3.0, 0.35, 1.6).f(F::Stone, [176, 170, 158]),
    t(Cat::Walls, &["ruined wall", "broken wall", "crumbling wall"], B::ScenicFlat, "Ruined wall", "A wall falling down at one end").z(3.4, 0.35, 2.2).f(F::Stone, [176, 170, 158]),
    t(Cat::Walls, &["castle wall", "battlements", "rampart", "crenellations"], B::ScenicFlat, "Castle wall", "A stone wall with battlements").z(5.0, 0.5, 3.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Walls, &["log cabin wall", "stacked logs"], B::ScenicFlat, "Log cabin wall", "Stacked logs").z(3.6, 0.24, 2.4).f(F::Timber, [140, 96, 60]),
    t(Cat::Walls, &["stud wall", "bare frame wall"], B::ScenicFlat, "Stud wall", "The bare wooden bones of a wall").z(3.0, 0.1, 2.4).f(F::Wood, [196, 160, 108]),
    t(Cat::Walls, &["shoji screen", "paper screen", "shoji"], B::ScenicFlat, "Shoji screen", "A Japanese paper screen").z(1.8, 0.06, 2.1).f(F::Timber, [84, 56, 36]),
    t(Cat::Walls, &["beamed ceiling", "ceiling piece"], B::Scenic, "Beamed ceiling", "A ceiling with beams, on posts").z(4.0, 3.0, 2.8).f(F::Plaster, [224, 216, 200]),
    t(Cat::Doors, &["stable door", "dutch door", "split door"], B::ScenicFlat, "Stable door", "A door whose top and bottom open separately").z(1.0, 0.14, 2.1).f(F::Wood, [156, 112, 72]),
    t(Cat::Doors, &["saloon doors", "swing doors", "batwing doors"], B::ScenicFlat, "Saloon doors", "Western bar doors").z(1.5, 0.16, 2.2).f(F::Timber, [140, 96, 60]),
    t(Cat::Doors, &["revolving door"], B::ScenicRound, "Revolving door", "A hotel door that turns").z(2.2, 2.2, 2.5).f(F::Metal, [180, 150, 84]),
    t(Cat::Doors, &["sliding doors", "patio doors"], B::ScenicFlat, "Sliding doors", "Two big panes that slide").z(2.4, 0.14, 2.2).f(F::Painted, [236, 232, 224]),
    t(Cat::Doors, &["barn door", "sliding barn door"], B::ScenicFlat, "Barn door", "A plank door hung from a rail").z(2.0, 0.14, 2.4).f(F::Timber, [140, 96, 60]),
    t(Cat::Doors, &["garage door", "roller door"], B::ScenicFlat, "Garage door", "A wide panelled door").z(2.6, 0.14, 2.2).f(F::Painted, [236, 232, 224]),
    t(Cat::Doors, &["castle door", "dungeon door", "church door"], B::ScenicFlat, "Castle door", "Heavy planks in a stone arch").z(2.4, 0.4, 3.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Doors, &["cell door", "prison bars", "jail door"], B::ScenicFlat, "Cell door", "Iron bars that swing open").z(1.2, 0.12, 2.2).f(F::Steel, [58, 60, 66]),
    t(Cat::Doors, &["trap door", "trapdoor", "hatch"], B::Scenic, "Trap door", "A hatch with a lid that lifts").z(1.2, 1.2, 0.2).f(F::Wood, [156, 112, 72]),
    t(Cat::Doors, &["bay window"], B::Scenic, "Bay window", "A window that juts out on three sides").z(2.6, 0.9, 2.6).f(F::Painted, [198, 188, 164]),
    t(Cat::Doors, &["bow window"], B::ScenicFlat, "Bow window", "A window that curves out").z(3.0, 0.1, 2.6).f(F::Painted, [198, 188, 164]),
    t(Cat::Doors, &["sash window", "sliding sash"], B::ScenicFlat, "Sash window", "A window in two halves that slide").z(1.0, 0.12, 1.6).f(F::Painted, [236, 232, 224]),
    t(Cat::Doors, &["leaded window", "lattice window", "diamond window"], B::ScenicFlat, "Leaded window", "Little diamond panes").z(1.2, 0.1, 1.4).f(F::Timber, [140, 96, 60]),
    t(Cat::Doors, &["stained glass window", "church window"], B::ScenicFlat, "Stained glass window", "Coloured glass under a pointed arch").z(1.4, 0.16, 3.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Doors, &["lancet window"], B::ScenicFlat, "Lancet window", "A narrow pointed window").z(1.1, 0.3, 2.6).f(F::Stone, [176, 170, 158]),
    t(Cat::Doors, &["arrow slit", "arrow loop", "castle window"], B::ScenicFlat, "Arrow slit", "A narrow slit in a stone wall").z(1.4, 0.4, 2.4).f(F::Stone, [176, 170, 158]),
    t(Cat::Doors, &["fanlight", "sunburst window", "transom window"], B::ScenicFlat, "Fanlight", "A half-round window for over a door").z(1.4, 0.1, 0.75).f(F::Painted, [236, 232, 224]),
    t(Cat::Doors, &["picture window"], B::ScenicFlat, "Picture window", "One wide window").z(2.6, 0.12, 1.6).f(F::Painted, [236, 232, 224]),
    t(Cat::Doors, &["shop front", "shop window", "storefront"], B::ScenicFlat, "Shop front", "A shop with a door and two windows").z(4.0, 0.16, 3.2).f(F::Painted, [92, 132, 108]),
    t(Cat::Doors, &["window seat", "window nook"], B::Scenic, "Window seat", "A cushioned seat under a window").z(1.8, 0.6, 2.5).f(F::Painted, [198, 188, 164]),
    t(Cat::Doors, &["skylight", "roof window"], B::Scenic, "Skylight", "A glass pyramid for a roof").z(1.6, 2.0, 0.7).f(F::Steel, [58, 60, 66]).p(Place::OnTop),
    t(Cat::Roofs, &["gambrel roof", "barn roof"], B::Scenic, "Gambrel roof", "A barn roof: two slopes each side").z(4.0, 3.0, 1.8).f(F::Painted, [122, 62, 50]).p(Place::OnTop),
    t(Cat::Roofs, &["mansard roof", "french roof", "parisian roof"], B::Scenic, "Mansard roof", "A steep Paris roof with little windows").z(4.0, 3.0, 1.8).f(F::Painted, [84, 88, 100]).p(Place::OnTop),
    t(Cat::Roofs, &["butterfly roof", "v roof"], B::Scenic, "Butterfly roof", "A roof that dips in the middle").z(4.0, 3.0, 0.9).f(F::Painted, [84, 88, 100]).p(Place::OnTop),
    t(Cat::Roofs, &["saltbox roof", "catslide roof"], B::Scenic, "Saltbox roof", "One short slope and one long").z(4.0, 3.0, 1.6).f(F::Painted, [122, 62, 50]).p(Place::OnTop),
    t(Cat::Roofs, &["sawtooth roof", "factory roof"], B::Scenic, "Sawtooth roof", "A row of factory slopes with glass").z(5.0, 3.0, 1.0).f(F::Painted, [84, 88, 100]).p(Place::OnTop),
    t(Cat::Roofs, &["thatched roof", "thatch roof", "cottage roof"], B::Scenic, "Thatched roof", "A thick straw roof").z(4.0, 3.0, 1.8).f(F::Timber, [176, 146, 88]).p(Place::OnTop),
    t(Cat::Roofs, &["spire", "steeple", "church spire"], B::ScenicRound, "Spire", "A tall point for a tower").z(1.4, 1.4, 3.4).f(F::Painted, [84, 88, 100]).p(Place::OnTop),
    t(Cat::Roofs, &["onion dome", "russian dome"], B::ScenicRound, "Onion dome", "A bulging pointed dome").z(1.6, 1.6, 2.4).f(F::Painted, [58, 112, 128]).p(Place::OnTop),
    t(Cat::Roofs, &["chimney", "chimney stack", "chimney pots"], B::Scenic, "Chimney", "A brick stack with pots").z(0.9, 0.6, 1.6).f(F::Brick, [158, 80, 62]).p(Place::OnTop),
    t(Cat::Roofs, &["dormer", "dormer window", "attic window"], B::Scenic, "Dormer", "A little window that sticks out of a roof").z(1.2, 1.0, 1.5).f(F::Painted, [236, 232, 224]).p(Place::OnTop),
    t(Cat::Roofs, &["pediment", "temple top"], B::Scenic, "Pediment", "A triangle for over columns or a door").z(3.0, 0.4, 1.0).f(F::Stone, [222, 218, 210]).p(Place::OnTop),
    t(Cat::Roofs, &["awning", "shop awning"], B::Scenic, "Awning", "A striped cloth over a door or window").z(2.4, 1.0, 1.0).f(F::Canvas, [236, 226, 204]).p(Place::OnTop),
    t(Cat::Roofs, &["portico", "temple front", "temple", "greek temple"], B::Scenic, "Portico", "Columns, steps and a triangle on top").z(5.4, 2.6, 4.2).f(F::Stone, [222, 218, 210]),
    t(Cat::Roofs, &["porch", "veranda", "verandah"], B::Scenic, "Porch", "A roofed deck for the front of a house").z(4.0, 1.6, 2.8).f(F::Timber, [140, 96, 60]),
    t(Cat::Roofs, &["gazebo", "bandstand", "summerhouse"], B::ScenicRound, "Gazebo", "An eight-sided garden shelter").z(3.0, 3.0, 3.2).f(F::Painted, [236, 232, 224]),
    t(Cat::Roofs, &["pavilion", "kiosk roof", "shelter"], B::Scenic, "Pavilion", "A roof on four posts").z(3.0, 3.0, 3.2).f(F::Painted, [236, 232, 224]),
    t(Cat::Roofs, &["pergola", "arbour", "arbor"], B::Scenic, "Pergola", "Beams overhead with climbing leaves").z(3.4, 2.0, 2.4).f(F::Wood, [156, 112, 72]),
    t(Cat::Roofs, &["greenhouse", "conservatory", "glasshouse"], B::Scenic, "Greenhouse", "A glass house").z(2.6, 3.0, 2.8).f(F::Painted, [236, 232, 224]),
    t(Cat::Roofs, &["market stall", "stall", "street stall"], B::Scenic, "Market stall", "A counter under a striped cover").z(2.2, 1.4, 2.5).f(F::Wood, [156, 112, 72]),
    t(Cat::Roofs, &["marquee", "tent"], B::Scenic, "Marquee", "A cloth tent with an open front").z(3.4, 3.0, 3.0).f(F::Canvas, [226, 214, 186]),
    t(Cat::Roofs, &["tepee", "tipi", "wigwam"], B::ScenicRound, "Tepee", "A cone tent on poles").z(2.8, 2.8, 3.2).f(F::Canvas, [226, 214, 186]),
    t(Cat::Roofs, &["thatched hut", "round hut", "mud hut"], B::ScenicRound, "Thatched hut", "A round hut with a straw roof").z(3.4, 3.4, 3.0).f(F::Plaster, [186, 142, 98]),
    t(Cat::Roofs, &["bell tower", "belfry", "campanile"], B::Scenic, "Bell tower", "A tower with a bell in the top").z(1.6, 1.6, 5.0).f(F::Plaster, [214, 196, 164]),
    t(Cat::Roofs, &["clock tower"], B::Scenic, "Clock tower", "A tower with a clock").z(1.5, 1.5, 5.0).f(F::Brick, [158, 80, 62]),
    t(Cat::Roofs, &["castle tower", "fort tower"], B::ScenicRound, "Castle tower", "A round stone tower with battlements").z(2.0, 2.0, 4.2).f(F::Stone, [176, 170, 158]),
    t(Cat::Roofs, &["watchtower", "lookout tower", "guard tower"], B::Scenic, "Watchtower", "A lookout on legs, with a ladder").z(1.8, 1.8, 4.6).f(F::Timber, [140, 96, 60]),
    t(Cat::Roofs, &["lighthouse"], B::ScenicRound, "Lighthouse", "A red and white lighthouse with a lamp").z(1.8, 1.8, 5.0).f(F::Painted, [236, 232, 224]),
    t(Cat::Roofs, &["windmill"], B::ScenicRound, "Windmill", "A mill with four sails").z(3.6, 3.6, 4.8).f(F::Painted, [236, 232, 224]),
    t(Cat::Roofs, &["minaret"], B::ScenicRound, "Minaret", "A slim tower with a balcony").z(1.2, 1.2, 5.0).f(F::Plaster, [226, 206, 166]),
    t(Cat::Roofs, &["pagoda"], B::Scenic, "Pagoda", "A tower of curling roofs").z(3.0, 3.0, 4.8).f(F::Painted, [168, 52, 44]),
    t(Cat::Details, &["fireplace", "hearth"], B::Scenic, "Fireplace", "A fire in a stone surround").z(1.8, 0.6, 1.5).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["mantelpiece", "mantel", "fire surround"], B::Scenic, "Mantelpiece", "The shelf and sides of a fireplace").z(1.8, 0.35, 1.3).f(F::Painted, [236, 232, 224]),
    t(Cat::Details, &["throne", "kings chair"], B::Scenic, "Throne", "A king's chair").z(1.0, 0.9, 2.0).f(F::Painted, [176, 138, 60]),
    t(Cat::Details, &["altar"], B::Scenic, "Altar", "A church altar with candles").z(1.8, 0.8, 1.0).f(F::Stone, [222, 218, 210]),
    t(Cat::Details, &["pulpit"], B::ScenicRound, "Pulpit", "A raised place to preach from").z(1.2, 1.2, 2.0).f(F::Wood, [156, 112, 72]),
    t(Cat::Details, &["wishing well", "stone well", "village well"], B::Scenic, "Wishing well", "A stone well with a little roof").z(1.6, 1.6, 2.4).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["fountain"], B::ScenicRound, "Fountain", "A tiered fountain with water").z(2.4, 2.4, 2.2).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["statue", "monument"], B::ScenicRound, "Statue", "A robed figure on a block").z(0.9, 0.9, 2.6).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["gravestone", "headstone", "tombstone"], B::Scenic, "Gravestone", "A rounded gravestone").z(0.7, 0.3, 1.0).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["tomb", "sarcophagus", "crypt"], B::Scenic, "Tomb", "A stone coffin").z(2.0, 0.9, 0.9).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["juliet balcony", "balconet"], B::Scenic, "Juliet balcony", "A shallow balcony with iron rails").z(1.8, 0.6, 1.1).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["signpost", "finger post"], B::Scenic, "Signpost", "A post with pointing signs").z(1.6, 0.1, 2.4).f(F::Wood, [156, 112, 72]),
    t(Cat::Details, &["finial"], B::ScenicRound, "Finial", "A turned ornament for the top of a post").z(0.3, 0.3, 0.6).f(F::Stone, [222, 218, 210]).p(Place::OnTop),
    t(Cat::Details, &["urn", "garden urn"], B::ScenicRound, "Urn", "A stone vase").z(0.6, 0.6, 0.9).f(F::Stone, [176, 170, 158]),
    t(Cat::Details, &["crown moulding", "crown molding", "ceiling moulding"], B::ScenicFlat, "Crown moulding", "Fancy trim for the top of a wall").z(2.4, 0.2, 0.25).f(F::Painted, [236, 232, 224]),
    t(Cat::Details, &["skirting board", "baseboard"], B::ScenicFlat, "Skirting board", "Trim for the foot of a wall").z(2.4, 0.04, 0.18).f(F::Painted, [236, 232, 224]),
    t(Cat::Details, &["ceiling beams", "rafters", "exposed beams"], B::Scenic, "Ceiling beams", "A row of beams to hang overhead").z(4.0, 3.0, 0.25).f(F::Timber, [92, 60, 38]).p(Place::OnTop),
    t(Cat::Details, &["scaffolding", "scaffold"], B::Scenic, "Scaffolding", "Steel poles and planks").z(4.0, 1.2, 4.5).f(F::Metal, [150, 152, 160]),
    t(Cat::Details, &["ships mast", "mast", "sail"], B::Scenic, "Ship's mast", "A mast with a square sail").z(3.4, 0.3, 5.0).f(F::Timber, [140, 96, 60]),
    t(Cat::Details, &["picket fence"], B::ScenicFlat, "Picket fence", "A white garden fence").z(2.4, 0.1, 1.0).f(F::Painted, [236, 232, 224]),
    t(Cat::Details, &["farm fence", "post and rail fence", "ranch fence"], B::ScenicFlat, "Farm fence", "Posts and three rails").z(3.6, 0.14, 1.1).f(F::Timber, [140, 96, 60]),
    t(Cat::Details, &["iron fence", "spiked fence", "park railings"], B::ScenicFlat, "Iron fence", "Black iron railings with spikes").z(2.4, 0.06, 1.3).f(F::Steel, [58, 60, 66]),
    t(Cat::Details, &["chain link fence", "wire fence", "mesh fence"], B::ScenicFlat, "Chain link fence", "See-through wire mesh").z(3.0, 0.06, 2.0).f(F::Metal, [170, 174, 180]),
    t(Cat::Details, &["palisade", "stockade", "stake fence"], B::ScenicFlat, "Palisade", "Pointed logs side by side").z(3.0, 0.2, 2.2).f(F::Timber, [140, 96, 60]),
    t(Cat::Details, &["trellis", "lattice", "garden lattice"], B::ScenicFlat, "Trellis", "A wooden grid for climbing plants").z(1.4, 0.05, 2.0).f(F::Wood, [156, 112, 72]),
    t(Cat::Details, &["garden gate", "picket gate"], B::ScenicFlat, "Garden gate", "A small gate that swings").z(1.2, 0.12, 1.2).f(F::Painted, [236, 232, 224]),
    t(Cat::Details, &["iron gates", "manor gates", "park gates"], B::ScenicFlat, "Iron gates", "Grand iron gates between stone posts").z(3.6, 0.4, 2.6).f(F::Steel, [58, 60, 66]),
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
