// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.6 Fixed Size Arrays
// Prints exactly what fixed_size_arrays.py prints. The claims about a constant
// length and about copying are checked with assertions, which print nothing
// when they pass.

// Watch out: the length can be a constant
const DAYS: usize = 7;

// Code 5.6.2
fn main() {
    // seven values of u32 type
    let mut steps: [u32; 7] = [4200, 8100, 6500, 9900, 7300, 12000, 3000];
    println!("days: {}, first day: {}", steps.len(), steps[0]);

    // change one item in place
    steps[6] = 3500;
    println!("updated steps: {steps:?}");

    // seven zeros
    let counts = [0; 7];
    println!("next week: {counts:?}");

    let by_const = [0; DAYS];
    assert_eq!(by_const, counts);

    // an array of numbers is copied by assignment
    let backup = steps;
    steps[0] = 0;
    assert_eq!((backup[0], steps[0]), (4200, 0));
    assert_eq!(steps[steps.len() - 1], 3500);
}
