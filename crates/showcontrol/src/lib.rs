// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! # stagecraft-showcontrol
//!
//! The show-control / cue-playback engine of Stagecraft 3D, kept apart from the set, scene and
//! drawing code so a live show can be run, paused, panicked or triggered from outside reliably.
//!
//! - [`model`]: the saved data – a [`model::Workspace`] holds cue lists (with playheads), cue
//!   carts (grids without playheads), cues, group cues and settings.
//! - [`engine`]: the deterministic cue state machine. The host sends [`engine::Command`]s and
//!   advances time with [`engine::Engine::tick`]; the engine answers with
//!   [`engine::Effect`]s (start this sound, stop that one…) and [`engine::Event`]s (for the
//!   screen and `/listen` clients). The engine never touches audio, lights or the stage itself.
//! - [`command`]: the OSC command interface (QLab-style addresses), permission scopes
//!   (View / Edit / Control), Override Controls and replies.
//! - [`bridge`]: OSC over UDP and TCP (SLIP), the plain-text UDP port, reply ports and
//!   `/listen` broadcasts.
//! - [`osc`]: OSC 1.0 message encoding and decoding.
//! - [`lighting`]: the lighting state history behind Lighting Back.
//!
//! Since 0.10: linked sound + lighting cues (one GO fires both, with their own offsets), the
//! per-cue *Keep audio playing* / *Stop on next GO* policy with the workspace's Spacebar mode
//! (stop and GO in one press, or stop first and GO on the next press), and link / separate
//! helpers on the workspace.
//!
//! Everything here is plain Rust with no user-interface or platform code, so it is tested on
//! its own (`cargo test -p stagecraft-showcontrol`).

pub mod bridge;
pub mod command;
pub mod connections;
pub mod engine;
pub mod lighting;
pub mod model;
pub mod osc;

pub use engine::{Command, CueState, Effect, Engine, Event};
pub use connections::*;
pub use model::*;
