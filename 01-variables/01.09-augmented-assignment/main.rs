// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.9 Augmented Assignment
// Prints the same numbers as augmented.py, each with a label. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 1.9.2
fn main() {
    // declare score as mutable, with an explicit i32 type
    let mut score: i32 = 10;
    println!("Initial score is {score}");

    score += 5;
    println!("Score += 5 is {score}");
    score -= 3;
    println!("Score -= 3 is {score}");
    score *= 2;
    println!("Score *= 2 is {score}");
    // Rust has no **= operator, the power is a method call
    score = score.pow(2);
    println!("Score squared is {score}");
    // dividing two integers gives an integer, like // in Python
    score /= 10;
    println!("Score /= 10 is {score}");
    score %= 10;
    println!("Score %= 10 is {score}");

    checks();
}

fn checks() {
    // Watch out: / on integers rounds toward zero, Python's // rounds down
    let mut n = -7;
    n /= 2;
    assert_eq!(n, -3);

    // Watch out: an i32 has a largest value
    assert_eq!(i32::MAX, 2147483647);
}
