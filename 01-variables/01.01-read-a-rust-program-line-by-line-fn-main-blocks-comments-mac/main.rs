// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.1 Reading a Rust Program Line by Line
// Prints exactly what labels.py prints.

// Prints three shipping labels.
fn main() {
    println!("Label 1: Lisbon");
    print!("Label 2: "); // print! stays on the line
    println!("Porto");
    /* The next label is
       printed last. */
    println!("Label 3: Faro"); // a trailing comment
}
