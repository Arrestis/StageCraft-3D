// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Build Keywords: every word and pattern the generator understands, with an example of each.
//! The things come straight from the [lexicon](crate::lexicon); the describing words are
//! listed here. The app's Build Keywords guide and the manual are made from this list, and the
//! tests check every word and example against the parser.

use crate::lexicon::{Cat, TERMS};
use std::sync::OnceLock;

pub struct Keyword {
    /// The word or pattern, as shown.
    pub word: &'static str,
    /// Other words for the same thing.
    pub also: &'static [&'static str],
    /// What it does, in a few words.
    pub what: &'static str,
    /// What clicking it adds to the prompt.
    pub insert: &'static str,
    /// A whole prompt that uses it.
    pub example: String,
}

impl Keyword {
    /// All its words, for the manual's tables: "sofa, couch, settee".
    pub fn all_words(&self) -> String {
        std::iter::once(self.word).chain(self.also.iter().copied()).collect::<Vec<_>>().join(", ")
    }
    /// Does it match what was typed in the search box?
    pub fn matches(&self, q: &str) -> bool {
        q.is_empty() || self.all_words().to_lowercase().contains(q) || self.what.to_lowercase().contains(q)
    }
}

pub struct Category {
    pub title: &'static str,
    pub intro: &'static str,
    pub words: Vec<Keyword>,
}

/// Ready-to-run prompts.
pub const EXAMPLES: &[&str] = &[
    "create a box 1m x 2m with a door in the front and a house style triangular roof",
    "curved wall 4m wide 3m tall with a 90 degree arc and arched doorway",
    "curved cyclorama backdrop 8m wide 5m tall",
    "pleated red velour curtain 6m wide 4.5m tall",
    "oak tree 3.5m tall with wide leafy canopy and a boxwood hedge 2m long",
    "a brick wall 4m wide and 3m tall with a door in the centre and two windows",
    "a platform 3m x 2m x 0.6m with stairs on the left and a ramp on the right",
    "a room 5m x 4m x 3m with a door on the left and a window in the back",
    "a round tower 1.5m diameter and 3m tall with a cone roof and a door",
    "forest backdrop 9m wide 5m tall",
    "spiral stairs 2m diameter 3m high",
    "a stone gothic arch 2m wide and 3m tall with ivy",
    "curved stairs curving right 3m tall with banisters on both sides",
    "box 3m x 2m with 2 hinged flats in the front meeting in the middle that open outward, floral wallpaper inside and potted plants",
    "hinged book flat 2.4m wide 3m tall with wainscoting and climbing ivy",
];

const STAIRS_FLATS: &[Row] = &[
    ("curving left", &["curve left", "turn left", "turning left", "left-hand stairs", "anticlockwise"], "Curve Left: climbing from the bottom step, the stairs bend to your left (anticlockwise from above). Curved, spiral, L-shaped, winder, switchback and helical stairs", "curving left", "curved stairs curving left 2m tall"),
    ("curving right", &["curve right", "turn right", "turning right", "right-hand stairs", "clockwise"], "Curve Right: climbing, the stairs bend to your right (clockwise from above). The usual way", "curving right", "l shaped stairs 2.6m tall turning right"),
    ("mirrored", &["mirror left", "mirror right", "flipped", "mirror image"], "Mirror it left to right: doors and hinges change sides, stairs turn the other way", "mirrored", "a wall 3m x 2.4m with a door on the left mirrored"),
    ("mirrored front to back", &["flipped front to back"], "Mirror it front to back", "mirrored front to back", "a box 2m x 2m x 2m with a door in the front mirrored front to back"),
    ("upside down", &["flipped vertically"], "Turn it upside down, still standing on the floor", "upside down", "an arch 2m wide and 3m tall upside down"),
    ("step height", &["riser height"], "How high each step is; the number of steps follows the height", "step height 18cm", "stairs 1m wide 1.08m high step height 18cm"),
    ("step length", &["tread depth"], "How deep each step is (curved stairs: along the middle of the flight)", "tread depth 28cm", "curved stairs 2m high tread depth 30cm"),
    ("banister", &["banisters", "balustrade", "turned balusters"], "Turned timber balusters with newel posts", "with banisters", "stairs 1m wide 1.2m high with banisters"),
    ("railing", &["handrail", "modern rail"], "A timber handrail on slim iron balusters", "with a railing", "stairs 1m wide 1.2m high with a modern rail"),
    ("pipe rail", &["stage pipe", "pipe railings"], "Steel pipe rails, for backstage and escape stairs", "with pipe rails", "stairs 1m wide 1.8m high with pipe rails"),
    ("on both sides", &["on the left", "on the right", "both railings"], "Which side the railings go on, as you climb", "with banisters on both sides", "curved stairs curving right 3m tall with banisters on both sides"),
    ("hinged on the left", &["hinged on the right"], "The edge a hinged flat swings on", "hinged on the left", "a hinged flat 1.2m x 2.4m hinged on the left"),
    ("two flats meeting in the middle", &["2 hinged flats", "double flat doors", "french flats"], "On a box: two flats hinged on the corners that meet in the middle like doors", "with 2 hinged flats in the front meeting in the middle", "box 3m x 2m with 2 hinged flats in the front meeting in the middle"),
    ("open outward", &["outward opening", "open inward"], "Which way doors and flats swing", "that open outward", "bi-parting flats 2.4m wide 2.4m tall opening outward"),
    ("wallpaper", &["damask", "floral", "striped", "brick veneer", "peeling", "scenic paint"], "Wallpaper or a wall treatment on a flat or a box", "with floral wallpaper", "a wall 3m x 2.4m with striped wallpaper"),
    ("inside", &["outside"], "Which side the wallpaper goes on (boxes: inside; flats: front)", "with damask wallpaper inside", "a room 4m x 3m x 2.6m with damask wallpaper inside"),
    ("with plants", &["potted plants"], "Potted plants either side of the way in", "with potted plants", "a wall 3m x 2.4m with a door and potted plants"),
    ("climbing ivy", &["hanging vines", "ivy"], "Ivy draped along the top and climbing up one end", "with climbing ivy", "a flat 2.4m x 3m with climbing ivy"),
    ("window box", &["window boxes"], "Flowers in a box under each window", "with window boxes", "a wall 3m x 2.6m with two windows and window boxes"),
    ("ferns", &["shrubs"], "Ferns along the foot", "with ferns", "a wall 3m x 2.4m with ferns"),
    ("dressed", &["set dressed"], "Wallpaper and potted plants in one word", "dressed", "a dressed box 2m x 2m x 2.4m with a door"),
];

/// A describing word: the word, others like it, what it does, what it adds, an example.
type Row = (&'static str, &'static [&'static str], &'static str, &'static str, &'static str);

const OPENINGS: &[Row] = &[
    ("door", &["entrance door"], "A doorway with a frame and a door that opens", "with a door in the front", "a wall 3m x 2.6m with a door"),
    ("double door", &["double doors", "french doors"], "Two doors side by side", "with double doors", "a wall 4m x 2.8m with double doors"),
    ("doorway", &["entrance", "exit"], "A doorway with no door", "with a doorway", "a wall 3m x 2.6m with a doorway"),
    ("arched doorway", &[], "A doorway with a round top", "with an arched doorway", "a wall 3m x 2.8m with an arched doorway"),
    ("window", &["casement"], "A window with glass", "with a window", "a wall 3m x 2.6m with two windows"),
    ("arched window", &["gothic window"], "A window with a round top", "with an arched window", "a wall 3m x 2.8m with an arched window"),
    ("rose window", &["round window", "porthole"], "A round window", "with a rose window", "a stone wall 4m x 4m with a rose window"),
    ("shutter", &["shutters"], "Shutters either side of a window", "with shutters", "a wall 3m x 2.6m with a window and shutters"),
    ("opening", &["cutout", "hole"], "A plain hole", "with an opening", "a wall 3m x 2.6m with an opening 1m x 1m"),
    ("reveal", &[], "A deep lining, so the wall looks thick", "reveal 30cm", "a wall 3m x 2.6m with a doorway and reveal 30cm"),
    ("jamb", &["casing", "molding", "framed"], "A frame round an opening", "with casing", "a wall 3m x 2.6m with a doorway and casing"),
    ("sill", &[], "How high a window's bottom edge is", "sill 90cm", "a wall 3m x 2.6m with a window, sill 90cm"),
    ("wainscoting", &["panelling", "dado"], "Panels along the bottom of the walls", "with wainscoting", "a wall 4m x 3m with wainscoting"),
    ("hollow", &[], "Walls with a space inside", "hollow", "a hollow box 2m x 2m x 2m"),
    ("open front", &["open back", "open top"], "Leave a side out", "with an open front", "a box 2m x 1m x 2.2m with an open front"),
    ("triangular roof", &["gable roof", "pitched roof", "peaked roof", "house style roof"], "Two slopes and a triangle at the front", "with a triangular roof", "a box 2m x 2m with a triangular roof"),
    ("hip roof", &["hipped roof"], "Four slopes", "with a hip roof", "a box 3m x 2m with a hip roof"),
    ("pyramid roof", &[], "Four slopes to a point", "with a pyramid roof", "a box 2m x 2m with a pyramid roof"),
    ("cone roof", &["conical roof"], "Round and pointed", "with a cone roof", "a cylinder 1.5m diameter and 3m tall with a cone roof"),
    ("sloped roof", &["shed roof", "lean-to roof"], "One slope, high at the back", "with a sloped roof", "a box 2m x 2m with a sloped roof"),
    ("flat roof", &[], "A flat slab", "with a flat roof", "a box 2m x 2m with a flat roof"),
    ("steep / low", &[], "A steeper or flatter roof", "with a steep roof", "a box 2m x 2m with a steep roof"),
    ("overhang", &[], "How far the roof sticks out", "overhang 20cm", "a box 2m x 2m with a gable roof overhang 20cm"),
    ("cornice", &[], "A moulding along the top", "with a cornice", "a wall 4m x 3m with a cornice"),
    ("bevel", &[], "A sloping edge round the top", "with a 5cm bevel", "a box 1m x 1m x 1m with a 10cm bevel"),
];

const SIZES: &[Row] = &[
    ("m", &["cm", "mm"], "Metres, centimetres, millimetres", "2m", "a box 100cm x 2m x 900mm"),
    ("ft", &["in"], "Feet and inches (also 6'6\")", "6ft", "a flat 4ft x 8ft"),
    ("W x D", &[], "Width x depth (walls, arches and cloths: width x height)", "1m x 2m", "a box 1m x 2m"),
    ("W x D x H", &[], "Width x depth x height", "1m x 2m x 2.4m", "a box 1m x 2m x 2.4m"),
    ("wide", &["width"], "Width, across the stage", "2m wide", "a box 2m wide 1m deep 1m high"),
    ("deep", &["depth"], "Depth, front to back", "1m deep", "a box 2m wide 1m deep 1m high"),
    ("long", &["length"], "Length", "3m long", "a wall 3m long and 2.4m tall"),
    ("tall", &["high", "height"], "Height", "2.4m tall", "a wall 3m wide and 2.4m tall"),
    ("thick", &["wall thickness"], "Thickness of a wall", "10cm thick", "a wall 3m x 2.4m and 10cm thick"),
    ("diameter", &["across"], "Distance across something round", "1m diameter", "a cylinder 1m diameter and 2m tall"),
    ("radius", &[], "Distance from the middle of a curve to the outside", "radius 3m", "a curved wall radius 3m and 2.5m tall"),
    ("arc", &["deg", "degrees", "degree arc"], "How far round it curves: 90 is a quarter circle, 360 all the way", "90 degree arc", "a curved wall 4m wide 3m tall with a 120 degree arc"),
    ("curve", &["curved"], "Bends a wall, platform, cyc or stairs", "curved", "a curved wall 4m x 3m"),
    ("semicircle", &["quarter circle", "full circle"], "180, 90 or 360 degrees", "semicircle", "a semicircle platform 3m wide 30cm high"),
    ("convex", &["concave"], "Curves towards the audience (or away, as usual)", "convex", "a convex curved wall 3m x 2.5m"),
    ("chord", &[], "Straight across the ends of a curve", "chord 4m", "a curved wall chord 4m and 3m tall"),
    ("hung at", &["trim"], "Height of its bottom edge off the stage", "hung at 4m", "a border 8m wide hung at 4m"),
    ("small / big", &["tall", "wide"], "Smaller or bigger than usual, with no size", "big", "a big rock and a small bush"),
    ("front", &["downstage", "DS"], "The audience's side", "in the front", "a box 2m x 2m with a door in the front"),
    ("back", &["upstage", "US"], "The side furthest from the audience", "in the back", "a box 2m x 2m with a door in the back"),
    ("stage left", &["SL", "right"], "The audience's right", "on the right", "an oak tree stage left"),
    ("stage right", &["SR", "left"], "The audience's left", "on the left", "an oak tree stage right"),
    ("center", &["CS", "center stage", "middle"], "In the middle", "in the center", "a wall 4m x 3m with a door in the center"),
    ("both sides", &["all sides"], "Left and right, or all round", "on both sides", "a box 2m x 2m with a window on both sides"),
    ("top", &["bottom"], "The top or the underside", "open top", "a box 1m x 1m x 1m with an opening in the top"),
    ("on top", &[], "Put one part on another", "with a crate on top", "a platform 2m x 2m x 0.5m with a column on top"),
    ("corners", &[], "One at each corner", "with columns at the corners", "a platform 3m x 3m x 0.4m with columns at the corners"),
    ("on deck", &["on floor", "grounded"], "Stands on the stage", "on deck", "a box 1m x 1m x 1m on deck"),
];

const MATERIALS: &[Row] = &[
    ("wood", &["wooden", "luan", "plywood"], "Wood or ply", "wooden", "a wooden box 1m x 1m x 1m"),
    ("timber", &["pine", "oak"], "Natural timber", "timber", "a timber wall 3m x 2.4m"),
    ("bark", &[], "Tree bark", "bark", "a bark column 3m tall"),
    ("foliage", &["leaves", "moss", "grass"], "Green and leafy", "moss", "a moss wall 3m x 2.4m"),
    ("leafy", &["dense", "lush"], "More leaves (or more stars)", "leafy", "a leafy bush 1.2m wide"),
    ("sparse", &["thin"], "Fewer leaves", "sparse", "a sparse birch tree"),
    ("wide canopy", &[], "A spreading tree", "with a wide canopy", "an oak tree 4m tall with a wide canopy"),
    ("muslin", &["canvas"], "Plain stage cloth", "muslin", "a muslin backdrop 8m x 5m"),
    ("velour", &["velvet"], "Heavy curtain cloth", "velour", "a black velour curtain 4m x 4m"),
    ("pleated", &[], "Fuller folds", "pleated", "a pleated blue curtain 5m x 4m"),
    ("sheer", &["see-through", "translucent"], "See-through, like gauze", "sheer", "a sheer white curtain 4m x 4m"),
    ("sky / hills / forest / city / stars", &[], "What's painted on a backdrop", "with a sky", "a backdrop 8m x 5m with a sky"),
    ("brick", &[], "Brick red", "brick", "a brick wall 3m x 2.4m"),
    ("stone", &["concrete", "marble"], "Stone grey", "stone", "a stone column 3m tall"),
    ("plaster", &["stucco"], "Pale plaster", "plaster", "a plaster wall 3m x 2.4m"),
    ("metal", &["iron"], "Metal", "metal", "a metal platform 2m x 1m x 1m"),
    ("steel", &[], "Dark steel", "steel", "a steel frame 2m x 2.4m"),
    ("glass", &[], "Glass", "glass", "a glass wall 2m x 2.4m"),
    ("fabric", &["cloth", "upholstered"], "Upholstery or cloth", "fabric", "a red fabric sofa"),
    ("painted", &[], "Painted wood", "painted", "a painted flat 1.2m x 2.4m"),
    ("colours", &["red", "orange", "yellow", "green", "blue", "purple", "pink", "brown", "black", "white", "grey", "cream", "beige", "gold", "silver", "teal", "navy", "maroon"], "Before what they describe", "red", "a red box 1m x 1m x 1m with a blue door"),
    ("dark / light", &[], "A darker or lighter colour", "dark", "a dark green wall 3m x 2.4m"),
];

/// Every category, in the order of the guide.
pub fn categories() -> &'static [Category] {
    static ALL: OnceLock<Vec<Category>> = OnceLock::new();
    ALL.get_or_init(|| {
        let things = |c: Cat| -> Vec<Keyword> {
            TERMS.iter().filter(|t| t.cat == c).map(|t| Keyword { word: t.words[0], also: &t.words[1..], what: t.what, insert: t.words[0], example: t.try_it() }).collect()
        };
        let rows = |r: &'static [Row]| -> Vec<Keyword> { r.iter().map(|(word, also, what, insert, example)| Keyword { word, also, what, insert, example: example.to_string() }).collect() };
        let cat = |title, intro, words| Category { title, intro, words };
        vec![
            cat("Walls & Flats", "Straight walls, scenic flats and whole buildings.", things(Cat::Walls)),
            cat("Curved Pieces", "Anything round. Say how far round with an arc in degrees.", things(Cat::Curved)),
            cat("Backdrops & Curtains", "Cloths and curtains. Backdrops go upstage; borders hang overhead.", things(Cat::Drops)),
            cat("Foliage & Nature", "Trees, plants and rocks. Give one size and the rest follows.", things(Cat::Nature)),
            cat("Platforms & Wagons", "Things to stand on.", things(Cat::Platforms)),
            cat("Stairs & Arches", "Ways up, ways through and what holds them up.", things(Cat::Stairs)),
            cat("Arches & Columns", "Famous arches, columns and ruins.", things(Cat::Arches)),
            cat("Doors & Windows", "Doors and windows ready to stand in a set.", things(Cat::Doors)),
            cat("Roofs & Buildings", "Roofs to put on top, and towers, tents and shelters.", things(Cat::Roofs)),
            cat("Fences & Features", "Fences, gates, fireplaces, fountains and trim.", things(Cat::Details)),
            cat("Openings & Roofs", "Cut openings into a box or a wall, and put a roof on it.", rows(OPENINGS)),
            cat("Stairs, Hinged Flats & Set Dressing", "Turn curved stairs left or right, size the steps, add banisters; hinge flats so they open and shut; dress them with wallpaper and plants; mirror anything. On stage, turn any piece left or right with the yellow ring, Alt + drag or the ⟲ / ⟳ buttons, and mirror it from the Inspector.", rows(STAIRS_FLATS)),
            cat("Furniture & Props", "Things to sit on, eat at and hide in.", things(Cat::Furniture)),
            cat("Dimensions, Curves & Stage Directions", "Sizes in any unit, how far round, and where. With no unit, sizes are in metres (or feet, if you work in feet).", rows(SIZES)),
            cat("Materials", "What it's made of. Put these before what they describe: a red door, brick walls.", rows(MATERIALS)),
        ]
    })
}

/// Every keyword, in order.
pub fn all() -> impl Iterator<Item = &'static Keyword> {
    categories().iter().flat_map(|c| c.words.iter())
}
