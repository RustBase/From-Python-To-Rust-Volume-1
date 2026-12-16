// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.11 Looping over a Range with a Step
// Prints exactly what range_step.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 2.11.2
fn main() {
    // 0, 15, 30, 45
    for minute in (0..60).step_by(15) {
        println!("    check at minute {minute}");
    }

    // 10, 7, 4, 1
    for seconds in (1..=10).rev().step_by(3) {
        println!("    T-minus {seconds}");
    }

    checks();
}

fn checks() {
    // Watch out: rev() then step_by() is not step_by() then rev()
    let mut rev_then_step = String::new();
    for seconds in (0..11).rev().step_by(3) {
        rev_then_step.push_str(&format!("{seconds} "));
    }
    let mut step_then_rev = String::new();
    for seconds in (0..11).step_by(3).rev() {
        step_then_rev.push_str(&format!("{seconds} "));
    }
    assert_eq!(rev_then_step, "10 7 4 1 ");
    assert_eq!(step_then_rev, "9 6 3 0 ");

    // Watch out: a range written backwards is empty
    assert_eq!((10..0).count(), 0);
}
