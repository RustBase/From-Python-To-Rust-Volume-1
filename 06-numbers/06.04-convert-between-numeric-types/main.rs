// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.4 Converting Between Numeric Types
// Prints exactly what convert_numbers.py prints. The Takeaways and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 6.4.2
fn main() {
    // as: drops the fraction, like int()
    let temperature: f64 = 21.7;
    let whole = temperature as i64;
    println!("temperature: {temperature} -> {whole}");

    // from: an i32 always fits in an f64
    let count: i32 = 7;
    let as_float = f64::from(count);
    println!("count: {count} -> {as_float:?}");

    // try_from: an i64 may not fit in a u8
    for (index, level) in [200_i64, 300].into_iter().enumerate() {
        match u8::try_from(level) {
            Ok(byte) => println!("    level {index}: {level} -> byte {byte}"),
            Err(_) => println!("    level {index}: {level} -> out of range"),
        }
    }

    // Takeaway 1: toward zero for negative numbers too
    assert_eq!(-2.5_f64 as i64, -2);
    // Watch out: as never complains
    assert_eq!(300_i64 as u8, 44);
    assert_eq!(-1_i32 as u32, 4_294_967_295);
    assert_eq!(1e20_f64 as i32, i32::MAX);
    assert_eq!(f64::NAN as i32, 0);
    assert_eq!(temperature.round() as i64, 22);
    // Takeaway 5: from also converts a bool
    assert_eq!((u8::from(true), u8::from(false)), (1, 0));
    // Watch out: == needs the same type on both sides
    assert!(f64::from(count) != 1.0);
}
