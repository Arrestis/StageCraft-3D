// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! # stagecraft-objectgen
//!
//! Offline Text-to-Object for Stagecraft 3D. Three steps, no network and no outside models:
//!
//! 1. [`parse`]: a plain-English description ("a box 1m x 2m with a door in the front and a
//!    house style triangular roof") becomes a [`Recipe`].
//! 2. [`Recipe`]: the editable recipe – sizes, openings, roof, finishes. [`Recipe::tool_steps`]
//!    lists the tool operations in plain words, [`Recipe::fit`] keeps doors inside walls.
//! 3. [`build`]: the recipe becomes a list of [`Block`]s, each one something Stagecraft's own
//!    modelling tools make (box, cylinder, ramp, stairs, arch top, gable, hip…, plus hinges).
//!
//! [`keywords`] is the list of every word it understands: the same list drives the Build
//! Keywords guide in the app and is checked against the parser and the manual by the tests.
//!
//! Everything here is plain Rust with no user-interface code, so it is tested on its own
//! (`cargo test -p stagecraft-objectgen`).
//!
//! Directions: +X is the audience's right (stage left), Y is up, +Z faces the audience. An
//! object's front faces the audience; left and right are as seen from the front.

mod build;
mod cloth;
mod dressing;
mod curves;
mod draft;
mod furniture;
mod items;
pub mod keywords;
mod kinds;
mod lex;
pub mod lexicon;
mod nature;
mod parse;
mod rails;
mod recipe;
mod scenic;
mod shape;
mod vocab;

pub use lex::lengths;
pub use vocab::color_of as colour;
pub use build::{bounds, build, mirror_x, mirror_z, natural_turn_left, Block, Paint, Swing, Tool};
pub use curves::{arc_box, arc_outline};
pub use kinds::*;
pub use parse::{parse, ParseOptions, Parsed};
pub use recipe::*;
