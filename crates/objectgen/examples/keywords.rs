// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Prints the Build Keywords Reference for docs/manual/manual.txt:
//! `cargo run -p stagecraft-objectgen --example keywords`

use stagecraft_objectgen::keywords::{CATEGORIES, EXAMPLES};

fn main() {
    for c in CATEGORIES {
        println!("## {}\n\n{}\n", c.title, c.intro);
        println!("| Keyword | What it does | Example |");
        for k in c.words {
            println!("| {} | {} | {} |", k.word, k.what, k.example);
        }
        println!();
    }
    println!("## Ready-to-run descriptions\n");
    for e in EXAMPLES {
        println!("- {e}");
    }
}
