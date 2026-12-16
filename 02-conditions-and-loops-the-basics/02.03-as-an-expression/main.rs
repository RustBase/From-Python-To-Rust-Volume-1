// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.3 Conditional Expressions
// Prints exactly what if_expression.py prints. The claim about a block that
// ends in a semicolon is checked with an assertion, which prints nothing when
// it passes.

// Code 2.3.2
fn main() {
    let total = 42;
    let member = true;

    // one line: the value of the branch that runs
    let fee = if total >= 50 { 0 } else { 5 };

    // several lines: the last expression of the branch is its value
    let discount = if member {
        let tenth = total / 10;
        tenth.min(3)
    } else {
        0
    };

    println!("fee: {fee}");
    println!("discount: {discount}");
    println!("due: {}", total + fee - discount);

    checks();
}

fn checks() {
    // a block whose last line ends in a semicolon has the value ()
    let nothing = {
        let _ = 5;
    };
    assert_eq!(nothing, ());
}
