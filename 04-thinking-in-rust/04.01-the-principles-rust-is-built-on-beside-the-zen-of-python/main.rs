// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.1 The Design Principles of Rust
// Prints exactly what principles.py prints.

// Code 4.1.2
fn main() {
    // names with types that are checked
    let price: u32 = 250;
    let quantity: u32 = 3;
    let total = price * quantity;
    println!("total: {total} cents");

    // a value that may be missing says so in its type
    let coupon: Option<u32> = None;
    let saved = coupon.unwrap_or(0);
    println!("coupon saves: {saved} cents");

    // an operation that may fail hands back its failure as a value
    let stock = 2;
    let order: Result<u32, &str> = if quantity <= stock {
        Ok(quantity)
    } else {
        Err("not enough stock")
    };

    match order {
        Ok(units) => println!("units reserved: {units}"),
        Err(reason) => println!("order refused: {reason}"),
    }
}
