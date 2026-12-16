// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.2 Returning a Value
// Prints exactly what return_value.py prints. The single-expression form from
// the Takeaways is checked with assertions, which print nothing when they pass.

// Code 3.2.2
fn shipping(total: i32, weight_kg: i32) -> i32 {
    // leave early: orders of 50 or more ship free
    if total >= 50 {
        return 0;
    }
    // the last expression is the result of the function
    5 + 2 * weight_kg
}

fn main() {
    println!("order 60: shipping {}", shipping(60, 3));
    println!("order 20: shipping {}", shipping(20, 3));

    assert_eq!(shipping_one_expression(60, 3), shipping(60, 3));
    assert_eq!(shipping_one_expression(20, 3), shipping(20, 3));
}

// Takeaway 3: the whole body as one if expression
fn shipping_one_expression(total: i32, weight_kg: i32) -> i32 {
    if total >= 50 { 0 } else { 5 + 2 * weight_kg }
}
