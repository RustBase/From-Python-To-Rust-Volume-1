// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.11 Optional Values
// Prints exactly what option_in_two_minutes.py prints. The claim about
// unwrap_or is checked with assertions, which print nothing when they pass.

// Code 4.11.2
// the result is a u8 that may be missing
fn age_of(name: &str) -> Option<u8> {
    if name == "Mary" {
        return Some(36);
    }
    None
}

fn main() {
    for (index, name) in ["Mary", "John"].into_iter().enumerate() {
        match age_of(name) {
            Some(age) => println!("    name {index}: {name} is {age}"),
            None => println!("    name {index}: {name} not found"),
        }
    }

    // Takeaway 4: unwrap_or falls back on a default
    assert_eq!(age_of("Mary").unwrap_or(0), 36);
    assert_eq!(age_of("John").unwrap_or(0), 0);
}
