// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.6 Integer Division and Remainder
// Prints exactly what floor_division.py prints. The Watch out claim is checked
// with assertions, which print nothing when they pass.

// Code 6.6.4
fn seconds_to_minutes() {
    let total_seconds = 3725;

    // 62 whole minutes, and 5 seconds left over
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;

    println!("{total_seconds} s = {minutes} min {seconds} s");
}

// Code 6.6.2
fn main() {
    // the / and % operators round toward zero
    println!("toward zero: quotient {}, remainder {}", -7 / 2, -7 % 2);
    // the two methods give Python's answers
    let quotient = (-7_i32).div_euclid(2);
    let remainder = (-7_i32).rem_euclid(2);
    println!("rounded down: quotient {quotient}, remainder {remainder}");

    let utc_hour: i32 = 2;
    let shift: i32 = -5;
    let local_hour = (utc_hour + shift).rem_euclid(24);
    let day_shift = (utc_hour + shift).div_euclid(24);
    println!("local hour: {local_hour}, day shift: {day_shift}");

    seconds_to_minutes();

    // Watch out: with a negative divisor the methods and Python disagree
    assert_eq!(7_i32.div_euclid(-2), -3);
    assert_eq!(7_i32.rem_euclid(-2), 1);
    // Takeaway 3: the plain % would give -3
    assert_eq!((utc_hour + shift) % 24, -3);
}
