// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.6 Deferred Initialization
// Prints exactly what assign_later.py prints.

// Code 1.6.2
fn main() {
    // declare weight, inferred as f64 type
    let weight = 3.5;
    // declare band without a value
    let band;

    if weight < 1.0 {
        // the first assignment, band is inferred as &str type
        band = "small";
    } else if weight < 5.0 {
        band = "medium";
    } else {
        band = "large";
    }

    println!("{weight} kg: {band}");
}
