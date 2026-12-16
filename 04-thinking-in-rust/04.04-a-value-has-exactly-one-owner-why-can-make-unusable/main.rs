// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.4 Single Ownership
// Prints exactly what one_owner.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 4.4.2
fn main() {
    // name owns the text
    let name = String::from("Ana");
    println!("name: {name}");

    // the text moves: archived is the owner now
    let archived = name;
    println!("archived: {archived}");

    // println!("name: {name}"); does not build: name owns nothing anymore

    checks(archived);
}

// Watch out: a parameter becomes the new owner
fn file_away(name: String) -> usize {
    name.len()
}

fn checks(archived: String) {
    assert_eq!(file_away(archived), 3);

    // Watch out: numbers are copied, so both variables stay usable
    let count = 3;
    let other = count;
    assert_eq!(count + other, 6);
}
