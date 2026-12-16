// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.10 Rounding a Float
// Prints exactly what round_half_even.py prints. The Takeaways claim about the
// plain round method is checked with assertions, which print nothing when they
// pass.

// Code 6.10.2
fn main() {
    for (index, value) in [0.5_f64, 1.5, 2.5, 3.5].into_iter().enumerate() {
        // a half goes to the nearest even number, as in Python
        let rounded = value.round_ties_even();
        println!("    value {index}: {value} rounds to {rounded}");
    }

    // Takeaway 2: the plain round method sends a half away from zero
    assert_eq!(0.5_f64.round(), 1.0);
    assert_eq!(2.5_f64.round(), 3.0);
    // Watch out: other numbers are not affected
    assert_eq!(2.4_f64.round(), 2.4_f64.round_ties_even());
    assert_eq!(2.6_f64.round(), 2.6_f64.round_ties_even());
}
