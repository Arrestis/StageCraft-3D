// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Build Keywords: every word and pattern the generator understands, with an example of each.
//! The app's Build Keywords guide is made from this list, and the tests check every example
//! against the parser and every keyword against the manual.

pub struct Keyword {
    /// The word or pattern, as shown.
    pub word: &'static str,
    /// What it does, in a few words.
    pub what: &'static str,
    /// What clicking it adds to the prompt.
    pub insert: &'static str,
    /// A whole prompt that uses it.
    pub example: &'static str,
}

pub struct Category {
    pub title: &'static str,
    pub intro: &'static str,
    pub words: &'static [Keyword],
}

const fn k(word: &'static str, what: &'static str, insert: &'static str, example: &'static str) -> Keyword {
    Keyword { word, what, insert, example }
}

/// Ready-to-run prompts.
pub const EXAMPLES: &[&str] = &[
    "create a box 1m x 2m with a door in the front and a house style triangular roof",
    "a brick wall 4m wide and 3m tall with a door in the centre and two windows",
    "a platform 3m x 2m x 0.6m with stairs on the left and a ramp on the right",
    "a stone arch 2m wide and 3m tall",
    "a room 5m x 4m x 3m with a door on the left and a window in the back",
    "a red wooden shed 2m x 1.5m with a steep grey roof and a green door",
    "two stone columns 3m tall",
    "a round tower 1.5m diameter and 3m tall with a cone roof",
    "a booth 2m x 1m with an open front and a sloped blue roof",
    "stairs 1.2m wide and 0.9m high",
];

pub const CATEGORIES: &[Category] = &[
    Category {
        title: "Base shapes & scenic pieces",
        intro: "Start with one of these.",
        words: &[
            k("box", "A box, solid or hollow", "box", "a box 1m x 2m x 1m"),
            k("cube", "A box the same size every way", "cube", "a cube 1m"),
            k("wall", "A straight wall", "wall", "a wall 4m x 3m"),
            k("flat", "A scenic flat", "flat", "a flat 1.2m x 2.4m"),
            k("platform", "A raised platform (rostrum)", "platform", "a platform 2.4m x 1.2m x 0.4m"),
            k("riser", "A low platform", "riser", "a riser 2m x 1m x 20cm"),
            k("stage", "A large platform", "stage", "a stage 4m x 3m x 0.6m"),
            k("cylinder", "A round block", "cylinder", "a cylinder 60cm x 1m"),
            k("column", "A column with a base and a top", "column", "a column 3m tall"),
            k("pillar", "The same as a column", "pillar", "a pillar 40cm x 3m"),
            k("arch", "An arch to walk through", "arch", "an arch 2m wide and 3m tall"),
            k("stairs", "A flight of stairs", "stairs", "stairs 1m wide and 0.9m high"),
            k("steps", "The same as stairs; a number sets how many", "5 steps", "5 steps 1m wide"),
            k("ramp", "A sloping ramp", "ramp", "a ramp 1.2m wide 2.4m long 0.4m high"),
            k("table", "A table with four legs", "table", "a table 1.4m x 80cm x 75cm"),
            k("crate", "A wooden crate", "crate", "a crate 60cm"),
            k("frame", "An empty frame or portal", "frame", "a frame 1.2m x 2.2m"),
            k("house", "A box with a door and a roof", "house", "a house 2.4m x 2.4m"),
            k("shed", "A small house (also hut, booth, cottage)", "shed", "a shed 2m x 1.5m"),
            k("room", "Three walls, open to the audience (a box set)", "room", "a room 5m x 4m x 3m"),
            k("tower", "A tall box", "tower", "a tower 1.5m x 1.5m x 4m"),
            k("bench", "A low table to sit on", "bench", "a bench 1.5m wide"),
            k("cone", "A cone", "cone", "a cone 80cm x 1.2m"),
            k("ball", "A ball", "ball", "a ball 60cm"),
        ],
    },
    Category {
        title: "Dimensions & units",
        intro: "Give sizes in any of these. With no unit, sizes are in metres (or feet, if you work in feet).",
        words: &[
            k("m", "Metres", "2m", "a box 1m x 2m x 1m"),
            k("cm", "Centimetres", "50cm", "a box 100cm x 200cm x 100cm"),
            k("mm", "Millimetres", "600mm", "a box 1000mm x 2000mm x 900mm"),
            k("ft", "Feet (also 6'6\")", "6ft", "a flat 4ft x 8ft"),
            k("in", "Inches", "18in", "a crate 24in"),
            k("W x D", "Width x depth (walls and flats: width x height)", "1m x 2m", "a box 1m x 2m"),
            k("W x D x H", "Width x depth x height", "1m x 2m x 2.4m", "a box 1m x 2m x 2.4m"),
            k("wide", "Width, across the stage", "2m wide", "a box 2m wide 1m deep 1m high"),
            k("deep", "Depth, front to back", "1m deep", "a box 2m wide 1m deep 1m high"),
            k("long", "Length", "3m long", "a wall 3m long and 2.4m tall"),
            k("tall", "Height", "2.4m tall", "a wall 3m wide and 2.4m tall"),
            k("high", "Height", "2.4m high", "a box 1m x 2m and 2.4m high"),
            k("thick", "Thickness of a wall", "10cm thick", "a wall 3m x 2.4m and 10cm thick"),
            k("wall thickness", "Thickness of a hollow box's walls", "wall thickness 5cm", "a hollow box 2m x 2m x 2m with wall thickness 5cm"),
            k("diameter", "Distance across something round", "1m diameter", "a cylinder 1m diameter and 2m tall"),
            k("degrees", "How steep a roof is", "45 degrees", "a box 2m x 2m with a gable roof 45 degrees"),
        ],
    },
    Category {
        title: "Openings & cut-outs",
        intro: "Cut these into a box or a wall. Say which side they're on.",
        words: &[
            k("door", "A doorway with a frame and a door that opens", "with a door in the front", "a wall 3m x 2.6m with a door"),
            k("double doors", "Two doors side by side", "with double doors", "a wall 4m x 2.8m with double doors"),
            k("doorway", "A doorway with no door", "with a doorway", "a wall 3m x 2.6m with a doorway"),
            k("archway", "A doorway with a rounded top", "with an archway", "a wall 3m x 2.8m with an archway"),
            k("window", "A window with glass", "with a window", "a wall 3m x 2.6m with two windows"),
            k("opening", "A plain hole", "with an opening", "a wall 3m x 2.6m with an opening 1m x 1m"),
            k("cutout", "The same as an opening", "with a cutout", "a flat 2m x 2.4m with a cutout 60cm x 60cm"),
            k("curtain", "A doorway with a drape in it", "with a curtain", "a wall 3m x 2.6m with a doorway and a curtain"),
            k("hollow", "Walls with a space inside", "hollow", "a hollow box 2m x 2m x 2m"),
            k("open front", "Leave out the front", "with an open front", "a box 2m x 1m x 2.2m with an open front"),
            k("open back", "Leave out the back", "with an open back", "a box 2m x 1m x 2.2m with an open back"),
            k("open top", "Leave out the top", "with an open top", "a box 1m x 1m x 1m with an open top"),
        ],
    },
    Category {
        title: "Roofs & tops",
        intro: "Put a roof on a box, a wall or a round tower.",
        words: &[
            k("triangular roof", "Two slopes and a triangle at the front", "with a triangular roof", "a box 2m x 2m with a triangular roof"),
            k("gable roof", "The same as a triangular roof", "with a gable roof", "a box 2m x 2m with a gable roof"),
            k("house style roof", "The same as a triangular roof", "with a house style roof", "a box 2m x 2m with a house style roof"),
            k("pitched roof", "The same as a triangular roof", "with a pitched roof", "a box 2m x 2m with a pitched roof"),
            k("hip roof", "Four slopes", "with a hip roof", "a box 3m x 2m with a hip roof"),
            k("pyramid roof", "Four slopes to a point", "with a pyramid roof", "a box 2m x 2m with a pyramid roof"),
            k("cone roof", "Round and pointed", "with a cone roof", "a cylinder 1.5m diameter and 3m tall with a cone roof"),
            k("flat roof", "A flat slab", "with a flat roof", "a box 2m x 2m with a flat roof"),
            k("sloped roof", "One slope, high at the back", "with a sloped roof", "a box 2m x 2m with a sloped roof"),
            k("steep / low", "A steeper or flatter roof", "with a steep roof", "a box 2m x 2m with a steep roof"),
            k("overhang", "How far the roof sticks out", "overhang 20cm", "a box 2m x 2m with a gable roof overhang 20cm"),
            k("bevel", "A sloping edge round the top", "with a 5cm bevel", "a box 1m x 1m x 1m with a 10cm bevel"),
        ],
    },
    Category {
        title: "Placement & faces",
        intro: "Left and right are as the audience sees it. The front faces the audience.",
        words: &[
            k("front", "The audience's side", "in the front", "a box 2m x 2m with a door in the front"),
            k("back", "The upstage side", "in the back", "a box 2m x 2m with a door in the back"),
            k("left", "The audience's left", "on the left", "a box 2m x 2m with a window on the left"),
            k("right", "The audience's right", "on the right", "a box 2m x 2m with a window on the right"),
            k("both sides", "Left and right", "on both sides", "a box 2m x 2m with a window on both sides"),
            k("center", "In the middle (or centre, middle)", "in the center", "a wall 4m x 3m with a door in the center"),
            k("top", "The top", "open top", "a box 1m x 1m x 1m with an opening in the top"),
            k("bottom", "The underside", "open bottom", "a box 1m x 1m x 1m with an opening in the bottom"),
            k("on top", "Put one part on another", "with a crate on top", "a platform 2m x 2m x 0.5m with a column on top"),
            k("corners", "One at each corner", "with columns at the corners", "a platform 3m x 3m x 0.4m with columns at the corners"),
            k("on floor", "Stands on the stage (everything does)", "on the floor", "a box 1m x 1m x 1m on the floor"),
            k("grounded", "The same as on floor", "grounded", "a grounded box 1m x 1m x 1m"),
        ],
    },
    Category {
        title: "Materials & colours",
        intro: "Put these before what they describe: a red door, brick walls, a grey roof.",
        words: &[
            k("wood", "Wood or ply", "wooden", "a wooden box 1m x 1m x 1m"),
            k("timber", "Natural timber", "timber", "a timber wall 3m x 2.4m"),
            k("brick", "Brick red", "brick", "a brick wall 3m x 2.4m"),
            k("stone", "Stone grey", "stone", "a stone column 3m tall"),
            k("plaster", "Pale plaster", "plaster", "a plaster wall 3m x 2.4m"),
            k("painted", "Painted wood", "painted", "a painted flat 1.2m x 2.4m"),
            k("metal", "Metal", "metal", "a metal platform 2m x 1m x 1m"),
            k("steel", "Dark steel", "steel", "a steel frame 2m x 2.4m"),
            k("fabric", "Upholstery or cloth", "fabric", "a fabric box 1m x 1m x 50cm"),
            k("curtain", "Curtain velvet", "curtain", "a curtain 3m x 3m"),
            k("glass", "Glass", "glass", "a glass wall 2m x 2.4m"),
            k("colours", "red, orange, yellow, green, blue, purple, pink, brown, black, white, grey, cream, beige, gold, silver, teal, navy, maroon", "red", "a red box 1m x 1m x 1m with a blue door"),
            k("dark / light", "A darker or lighter colour", "dark", "a dark green wall 3m x 2.4m"),
        ],
    },
];

/// Every keyword, in order.
pub fn all() -> impl Iterator<Item = &'static Keyword> {
    CATEGORIES.iter().flat_map(|c| c.words.iter())
}
