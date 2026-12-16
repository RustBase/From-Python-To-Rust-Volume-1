// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.7 Exponentiation
// Prints exactly what exponent.py prints. The Watch out claim is checked with
// an assertion, which prints nothing when it passes.

// Code 6.7.2
fn main() {
    let base: i64 = 2;
    let principal: f64 = 1000.0;
    let rate: f64 = 1.05;

    // an integer to a whole-number power
    let kilobyte = base.pow(10);
    println!("kilobyte: {kilobyte} bytes");

    // a floating-point number to a whole-number power
    let balance = principal * rate.powi(3);
    println!("balance: {balance:?}");

    // a floating-point number to a floating-point power
    let root = 2.0_f64.powf(0.5);
    println!("square root of 2: {root:?}");

    // Watch out: checked_pow reports an overflow as None
    assert_eq!(2_i32.checked_pow(31), None);
    assert_eq!(2_i32.checked_pow(30), Some(1_073_741_824));
    // Watch out: a release build wraps to this value, a debug build panics
    assert_eq!(2_i32.wrapping_pow(31), -2_147_483_648);
    // Takeaways 5 and 6: the functions are methods, and ln is the natural log
    let x: f64 = 4.0;
    assert_eq!(x.sqrt(), 2.0);
    assert_eq!(std::f64::consts::E.ln(), 1.0);
}
