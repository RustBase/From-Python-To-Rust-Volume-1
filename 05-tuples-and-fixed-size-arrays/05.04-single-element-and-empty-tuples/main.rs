// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.4 Single Element and Empty Tuples
// Prints exactly what single_and_empty.py prints. The Watch out claim is
// checked with an assertion, which prints nothing when it passes.

// Code 5.4.2
fn main() {
    // the comma makes it a tuple
    let one = (42,);
    // the empty tuple, also called the unit value
    let empty = ();

    println!("one-field tuple: {:?}", one);
    println!("its field: {}", one.0);
    println!("empty tuple: {:?}", empty);

    // Watch out: the type of a one-field tuple is written with the comma
    let typed: (i32,) = (42,);
    assert_eq!(typed, one);
}
