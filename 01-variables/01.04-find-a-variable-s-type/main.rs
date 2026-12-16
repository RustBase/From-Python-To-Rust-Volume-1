// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.4 Finding the Type of a Variable
// Prints the Rust type names. find_type.py prints the Python names for the same
// values, so the two outputs differ on purpose. The Watch out claim is checked
// with an assertion, which prints nothing when it passes.

// Code 1.4.2
use std::any::type_name_of_val;

fn main() {
    // declare count, inferred as i32 type
    let count = 3;
    // declare ratio, inferred as f64 type
    let ratio = 0.75;
    // declare name, inferred as &str type
    let name = "Mary";
    // declare paid, inferred as bool type
    let paid = true;

    println!("count: {}", type_name_of_val(&count));
    println!("ratio: {}", type_name_of_val(&ratio));
    println!("name: {}", type_name_of_val(&name));
    println!("paid: {}", type_name_of_val(&paid));

    // Watch out: an annotation changes the type a literal gets
    let small: u8 = 3;
    assert_eq!(type_name_of_val(&small), "u8");
}
