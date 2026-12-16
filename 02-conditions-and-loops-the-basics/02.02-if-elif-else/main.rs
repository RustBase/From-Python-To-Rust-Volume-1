// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.2 Conditional Branching
// Prints exactly what if_elif_else.py prints. The claim about the order of the
// tests is checked with an assertion, which prints nothing when it passes.

// Code 2.2.2
fn main() {
    // declare level, inferred as i32 type
    let level = 42;

    if level < 20 {
        println!("level {level}%: low, plug in");
    } else if level < 100 {
        println!("level {level}%: ok");
    } else {
        println!("level {level}%: full");
    }

    checks();
}

fn checks() {
    // the first true branch wins, so the order of the tests matters
    let level = 5;
    let picked;
    if level < 100 {
        picked = "ok";
    } else if level < 20 {
        picked = "low";
    } else {
        picked = "full";
    }
    assert_eq!(picked, "ok");
}
