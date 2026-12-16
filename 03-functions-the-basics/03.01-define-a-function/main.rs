// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.1 Defining a Function
// Prints exactly what define_function.py prints. The claim that a function can
// be defined below main is checked with an assertion, which prints nothing
// when it passes.

// Code 3.1.2
// two parameters of i32 type, and a result of i32 type
fn area(width: i32, height: i32) -> i32 {
    return width * height;
}

fn perimeter(width: i32, height: i32) -> i32 {
    return 2 * (width + height);
}

fn main() {
    let width = 4;
    let height = 3;

    println!("area: {}", area(width, height));
    println!("perimeter: {}", perimeter(width, height));

    // Takeaway 4: half_perimeter is defined below main
    assert_eq!(half_perimeter(width, height), 7);
}

fn half_perimeter(width: i32, height: i32) -> i32 {
    return width + height;
}
