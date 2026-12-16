// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.8 Clamping a Number to a Range
// Prints exactly what abs_min_max_clamp.py prints. The Takeaways and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 6.8.2
fn main() {
    // the two markers may arrive in reverse order
    let start: i32 = 10;
    let finish: i32 = 3;

    let distance = (start - finish).abs();
    let lower = start.min(finish);
    let higher = start.max(finish);
    println!("distance: {distance}");
    println!("range: {lower} to {higher}");

    let volume: i32 = 10;
    let change: i32 = -15;
    // clamp(0, 100) does the work of max(0) followed by min(100)
    let new_volume = (volume + change).clamp(0, 100);
    println!("new volume: {new_volume}");

    // Takeaway 3: clamp is max followed by min
    assert_eq!((volume + change).max(0).min(100), new_volume);
    // Watch out: the distance between two unsigned numbers
    assert_eq!(3_u32.abs_diff(10), 7);
}
