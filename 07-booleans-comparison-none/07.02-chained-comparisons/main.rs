// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.2 Chained Comparisons
// Prints exactly what chained_comparisons.py prints. The claims in the text are
// checked with assertions, which print nothing when they pass.

// Code 7.2.2
fn main() {
    for (index, temp) in [16, 18, 24, 25, 30, 31].into_iter().enumerate() {
        // each comparison is written out, and && joins the two
        let band = if 18 <= temp && temp < 25 {
            "comfortable"
        } else if 25 <= temp && temp <= 30 {
            "warm"
        } else {
            "out of range"
        };
        println!("    temp {index}: {temp}, {band}");

        // The same test as a range
        assert_eq!((18..25).contains(&temp), 18 <= temp && temp < 25);
        assert_eq!((25..=30).contains(&temp), 25 <= temp && temp <= 30);
        assert_eq!((..=30).contains(&temp), temp <= 30);
    }

    // Watch out: the value in the middle is evaluated twice
    let mut calls = 0;
    let mut read = || {
        calls += 1;
        20
    };
    let inside = 18 <= read() && read() < 25;
    assert!(inside);
    assert_eq!(calls, 2);
}
