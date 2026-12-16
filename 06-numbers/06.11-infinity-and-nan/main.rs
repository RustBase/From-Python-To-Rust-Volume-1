// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.11 Infinity and NaN
// Prints exactly what inf_nan.py prints. The Takeaways and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 6.11.2
fn main() {
    let readings = [21.5, f64::NAN, 22.0, 19.75, f64::NAN];

    // larger than any real reading
    let mut lowest = f64::INFINITY;
    println!("lowest so far: {lowest:?}");

    for (index, reading) in readings.into_iter().enumerate() {
        if reading.is_nan() {
            println!("    reading {index}: NaN, skipped");
            continue;
        }
        println!("    reading {index}: valid, {reading:?}");
        if reading < lowest {
            lowest = reading;
        }
    }

    println!("lowest: {lowest:?}");

    // Takeaway 4: every comparison with NaN is false
    let gap = readings[1];
    assert!(!(gap < 1.0) && !(gap > 1.0));
    // Watch out: NaN spreads
    assert!((gap + 1.0).is_nan() && (gap - 1.0).is_nan());
    assert!((gap * 1.0).is_nan() && (gap / 1.0).is_nan());
    assert!(f64::INFINITY > f64::MAX);
    assert!((1.0_f64 / 0.0).is_infinite());
}
