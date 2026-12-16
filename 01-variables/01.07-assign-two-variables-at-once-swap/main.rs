// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.7 Assigning and Swapping Multiple Variables
// Prints exactly what swap.py prints. The claim about std::mem::swap is checked
// with an assertion, which prints nothing when it passes.

// Code 1.7.2
fn main() {
    // declare left and right in one statement, both mutable,
    // both inferred as &str type
    let (mut left, mut right) = ("Ana", "Ben");
    println!("left: {left}, right: {right}");

    // swap the two values
    (left, right) = (right, left);
    println!("left: {left}, right: {right}");

    // note 3: std::mem::swap does the same job, here it swaps them back
    std::mem::swap(&mut left, &mut right);
    assert_eq!((left, right), ("Ana", "Ben"));
}
