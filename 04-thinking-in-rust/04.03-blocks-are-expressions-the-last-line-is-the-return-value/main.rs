// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.3 Blocks as Expressions
// Prints exactly what blocks_are_expressions.py prints. The Watch out claim is
// checked with an assertion, which prints nothing when it passes.

// Code 4.3.2
fn shipping(weight: i32) -> i32 {
    // the if chain is the last expression of the body
    if weight <= 1 {
        5
    } else if weight <= 5 {
        8
    } else {
        12
    }
}

fn main() {
    // a block on its own, used as a value
    let total = {
        let first = shipping(1);
        let second = shipping(3);
        first + second + shipping(9)
    };

    println!("total fees: {total}");

    // Watch out: a block whose last line ends in a semicolon has the value ()
    let nothing = {
        let _ = shipping(1);
    };
    assert_eq!(nothing, ());
}
