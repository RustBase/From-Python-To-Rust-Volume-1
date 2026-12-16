// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.12 Comparing Floats Safely
// Prints exactly what compare_floats.py prints. The Watch out claim about a
// tolerance that follows the size of the numbers is checked with an assertion,
// which prints nothing when it passes.

// Code 6.12.2
fn main() {
    let total: f64 = 0.1 + 0.2;
    println!("sum: {total}");

    let exact = if total == 0.3 { "equal" } else { "not equal" };
    println!("exact check: {exact}");

    // close enough: the difference is below the tolerance
    let near = (total - 0.3).abs() < 1e-9;
    let close = if near { "close" } else { "not close" };
    println!("tolerance check: {close}");

    // Watch out: a tolerance that follows the size of the numbers
    let (a, b): (f64, f64) = (1_000_000.1 + 0.2, 1_000_000.3);
    assert!((a - b).abs() <= 1e-9 * a.abs().max(b.abs()));
    // Watch out: for tens of millions the gap between neighbors is above 1e-9
    assert!(1e7_f64.next_up() - 1e7 > 1e-9);
}
