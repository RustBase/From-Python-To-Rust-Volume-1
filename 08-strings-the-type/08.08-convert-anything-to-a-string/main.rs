// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.8 Converting a Value to a String
// Prints exactly what to_string.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 8.8.2
fn main() {
    let length = 120;
    let width = 75.5;
    let grade = 'A';

    // each value (an i32, an f64 and a char) becomes a String
    let length_text = length.to_string();
    let width_text = width.to_string();
    let grade_text = grade.to_string();

    println!("Table spec: {length_text} x {width_text} cm, grade {grade_text}");
    // text can be measured, which a number cannot
    println!("The length has {} digits", length_text.len());
    // opening: bool and text have the method too
    assert_eq!("tea".to_string(), "tea");
    // Watch out: a whole floating-point number loses its .0
    assert_eq!(4.0_f64.to_string(), "4");
    assert_eq!(75.5_f64.to_string(), "75.5");
    // Watch out: Boolean values come out in lower case
    assert_eq!(true.to_string(), "true");
}
