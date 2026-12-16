// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.12 Looping Backward
// Prints exactly what loop_backwards.py prints. The Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 2.12.2
fn main() {
    let steps = ["fuel", "check", "ignite"];

    // the items of the array, last to first
    for (index, step) in steps.iter().rev().enumerate() {
        println!("    undo {index}: {step}");
    }

    // 3, 2, 1
    for count in (1..=3).rev() {
        println!("    countdown: {count}");
    }

    checks(steps);
}

fn checks(steps: [&str; 3]) {
    // Watch out: rev() leaves the list alone, reverse() changes it
    assert_eq!(steps, ["fuel", "check", "ignite"]);
    let mut flipped = steps;
    flipped.reverse();
    assert_eq!(flipped, ["ignite", "check", "fuel"]);

    // Watch out: a range leaves out its end, reversed or not
    let mut down = String::new();
    for i in (0..3).rev() {
        down.push_str(&format!("{i}"));
    }
    assert_eq!(down, "210");
}
