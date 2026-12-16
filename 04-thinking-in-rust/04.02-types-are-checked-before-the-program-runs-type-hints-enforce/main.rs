// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.2 Static Type Checking
// Prints the first line of what types_checked.py prints. The second call of the
// Python program cannot be written in Rust, which is the point of the recipe.

// Code 4.2.2
fn total_cents(price: u32, shipping: u32) -> u32 {
    price + shipping
}

fn main() {
    println!("total: {}", total_cents(250, 120));
    // total_cents("250", "120") does not build: the function takes numbers
}
