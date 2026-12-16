// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.7 Cloning a Value
// Prints exactly what clone_a_copy.py prints.

// Code 4.7.2
fn main() {
    let usual = String::from("rust");
    // a second, independent String
    let mut draft = usual.clone();
    draft.push_str(", beginner");

    println!("usual: {usual}");
    println!("draft: {draft}");
}
