// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.12 Errors as Return Values
// Prints exactly what result_in_two_minutes.py prints. The claim that the
// question mark stops at the first error is checked with assertions, which
// print nothing when they pass.

// Code 4.12.2
use std::num::ParseIntError;

// the result is an i32, or the error from parsing
fn add(first_text: &str, second_text: &str) -> Result<i32, ParseIntError> {
    // the question mark hands an error straight back to the caller
    let first = first_text.parse::<i32>()?;
    let second = second_text.parse::<i32>()?;
    Ok(first + second)
}

fn main() {
    let pairs = [("3", "5"), ("3", "x")];
    for (index, (first_text, second_text)) in pairs.into_iter().enumerate() {
        match add(first_text, second_text) {
            Ok(total) => println!("    pair {index}: total {total}"),
            Err(_) => println!("    pair {index}: error, not a number"),
        }
    }

    assert_eq!(add("3", "5"), Ok(8));
    assert!(add("x", "5").is_err());
    assert!(add("3", "x").is_err());
}
