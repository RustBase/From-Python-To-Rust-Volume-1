// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

//! Helpers for a shop's price labels.

// Recipe 3.5 Comments and docstrings
// Prints exactly what doc_comments.py prints.

// Code 3.5.2
/// Returns the whole dollars in a price given in cents.
fn whole_dollars(cents: u32) -> u32 {
    // integer division drops the cents
    cents / 100
}

fn main() {
    println!("1999 cents: {} dollars", whole_dollars(1999));
    println!("5 cents: {} dollars", whole_dollars(5));
}
