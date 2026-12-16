// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.5 True Division of Integers
// Prints exactly what true_division.py prints. The Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 6.5.2
fn main() {
    let total: u32 = 7;
    let count: u32 = 2;

    // between two integers, / gives an integer
    println!("integer division: {}", total / count);

    // convert both sides first
    let average = f64::from(total) / f64::from(count);
    println!("average: {average:?}");

    let even = 6.0 / 2.0;
    println!("even division: {even:?}");

    // the as form gives the same result
    assert_eq!(total as f64 / count as f64, average);
    // Watch out: convert before dividing, not after
    assert_eq!((total / count) as f64, 3.0);
    // Watch out: dividing a float by zero gives infinity
    assert_eq!(1.0_f64 / 0.0, f64::INFINITY);
    // Watch out: an integer divisor that is zero at run time has no result
    assert_eq!(total.checked_div(std::hint::black_box(0)), None);
}
