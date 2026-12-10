// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Prints the Build Keywords Reference for docs/manual/manual.txt:
//! `cargo run -p stagecraft-objectgen --example keywords`

use stagecraft_objectgen::keywords::{categories, EXAMPLES};

fn main() {
    for c in categories() {
        println!("## {}\n\n{}\n", c.title, c.intro);
        println!("| Words | What it does | Example |");
        for k in &c.words {
            println!("| {} | {} | {} |", k.all_words(), k.what, k.example);
        }
        println!();
    }
    println!("## Ready-to-run descriptions\n");
    for e in EXAMPLES {
        println!("- {e}");
    }
}
