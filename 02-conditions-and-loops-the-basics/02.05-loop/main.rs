// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.5 While Loops
// Prints exactly what while_loop.py prints. The claim that a while loop can
// run zero times is checked with an assertion, which prints nothing when it
// passes.

// Code 2.5.2
fn main() {
    // both variables change inside the loop, so both are mutable
    let mut balance = 100;
    let mut years = 0;

    while balance < 200 {
        balance += balance / 10;
        years += 1;
    }

    println!("{years} years, balance {balance}");

    checks();
}

fn checks() {
    // the condition is tested first: a balance that is already 200 loops zero times
    let mut balance = 200;
    let mut years = 0;
    while balance < 200 {
        balance += balance / 10;
        years += 1;
    }
    assert_eq!((years, balance), (0, 200));
}
