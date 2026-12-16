// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.7 Recursion
// Prints exactly what recursion.py prints. The claim that 21! does not fit in
// a u64 is checked with an assertion, which prints nothing when it passes.

// Code 3.7.2
fn factorial(num: u64) -> u64 {
    if num == 0 {
        // the base case
        1
    } else {
        // the function calls itself with a smaller number
        num * factorial(num - 1)
    }
}

fn main() {
    println!("5! = {}", factorial(5));
    println!("20! = {}", factorial(20));

    // Watch out: 20! times 21 does not fit in a u64
    assert_eq!(factorial(20).checked_mul(21), None);
}
