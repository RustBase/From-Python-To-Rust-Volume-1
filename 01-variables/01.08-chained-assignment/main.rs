// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.8 Chained Assignment
// Prints exactly what chained_assignment.py prints. The claims about the tuple
// form and the value of an assignment are checked with assertions, which print
// nothing when they pass.

// Code 1.8.2
fn main() {
    // declare home as mutable, because it will change
    let mut home = 0;
    // declare away, which keeps its value
    let away = 0;
    println!("home={home} away={away}");

    // only home changes
    home += 1;
    println!("home={home} away={away}");

    checks();
}

fn checks() {
    // note 2: the two declarations as one statement
    let (mut home, away) = (0, 0);
    home += 1;
    assert_eq!((home, away), (1, 0));

    // the value of an assignment is (), not the assigned value
    let mut score = 1;
    assert_eq!(score, 1);
    let result = score = 0;
    assert_eq!(result, ());
    assert_eq!(score, 0);
}
