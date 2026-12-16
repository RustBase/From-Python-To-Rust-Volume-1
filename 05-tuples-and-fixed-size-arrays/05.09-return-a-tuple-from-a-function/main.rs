// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.9 Returning a Tuple from a Function
// Prints exactly what return_a_tuple.py prints. The other order of arguments
// is checked with an assertion, which prints nothing when it passes.

// Code 5.9.2
// the result is a tuple of two i32 values
fn low_high(first: i32, second: i32) -> (i32, i32) {
    if first <= second {
        (first, second)
    } else {
        (second, first)
    }
}

fn main() {
    let (low, high) = low_high(85, 72);
    println!("low: {low}, high: {high}");

    assert_eq!(low_high(72, 85), (72, 85));
}
