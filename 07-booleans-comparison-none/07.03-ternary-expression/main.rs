// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.3 Ternary Expressions
// Prints exactly what ternary.py prints.

// Code 7.3.4, as a function so that one program runs both snippets
fn nested() {
    let orders = [(80, true), (80, false), (35, true), (20, false)];

    for (index, (total, member)) in orders.into_iter().enumerate() {
        // a chain: the second if is the else value of the first
        let size = if total >= 50 {
            "large"
        } else if total >= 30 {
            "medium"
        } else {
            "small"
        };
        // an if in each branch of another one
        let fee = if total >= 50 {
            if member { 0 } else { 4 }
        } else {
            if member { 5 } else { 9 }
        };
        println!("    order {index}: {total}, {size}, fee {fee}");
    }
}

// Code 7.3.2
fn main() {
    let stock = 0;
    let items = 3;

    let status = if stock > 0 { "in stock" } else { "sold out" };
    let noun = if items == 1 { "item" } else { "items" };

    println!("status: {status}");
    println!("cart: {items} {noun}");

    nested();
}
