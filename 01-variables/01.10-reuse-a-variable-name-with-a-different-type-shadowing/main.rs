// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.10 Shadowing a Variable Name
// Prints exactly what shadowing.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

use std::any::type_name_of_val;

// Code 1.10.2
fn main() {
    // declare field, inferred as &str type
    let field = "Lisbon";
    println!("field holds the text: {field}");

    // a new variable named field, inferred as usize type
    let field = field.len();
    println!("field now holds its length: {field}");

    // another new variable named field, also of usize type
    let field = 20 - field;
    println!("field now holds the room left: {field}");

    checks();
}

fn checks() {
    // each let makes a new variable with its own type
    let field = "Lisbon";
    assert_eq!(type_name_of_val(&field), "&str");
    let field = field.len();
    assert_eq!(type_name_of_val(&field), "usize");

    // Watch out: a shadow ends with its block
    let mode = "fast";
    {
        let mode = 2;
        assert_eq!(mode, 2);
    }
    assert_eq!(mode, "fast");
}
