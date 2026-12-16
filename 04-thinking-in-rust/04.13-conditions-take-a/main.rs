// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.13 Boolean Conditions
// Prints exactly what conditions_take_a_bool.py prints. The Watch out claim is
// checked with assertions, which print nothing when they pass.

// Code 4.13.2
fn main() {
    let jobs_waiting = 3;
    let errors = 0;
    let paused = false;

    // a number is compared with zero
    if jobs_waiting != 0 {
        println!("jobs waiting: {jobs_waiting}");
    }

    if errors != 0 {
        println!("errors: {errors}");
    } else {
        println!("no errors");
    }

    // a bool is used as it is
    if !paused {
        println!("queue is running");
    }
    // Watch out: Python's `if n:` is true for -2, so the test is != 0 and not > 0
    let balance = -2;
    assert!(balance != 0);
    assert!(!(balance > 0));
}
