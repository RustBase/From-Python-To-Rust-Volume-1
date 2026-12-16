// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.6 Scope Rules
// Prints exactly what scope_rules.py prints. The Watch out claim about let
// inside a block is checked with an assertion, which prints nothing when it
// passes.

// Code 3.6.2
fn main() {
    let scores = [72, 91, 85];
    // declared before the loop, because both are needed after it
    let mut total = 0;
    let mut last = 0;

    for score in scores {
        total += score;
        last = score;
    }

    // score does not exist here, last does
    println!("total: {total}, last seen: {last}");

    // declared before the if, assigned inside it
    let status;
    if total > 200 {
        status = "passed";
    } else {
        status = "failed";
    }

    println!("status: {status}");

    checks();
}

fn checks() {
    // Watch out: let inside a block declares a second variable, the outer one is unchanged
    let total = 0;
    for score in [72, 91, 85] {
        let mut total = 0;
        total += score;
        assert_eq!(total, score);
    }
    assert_eq!(total, 0);
}
