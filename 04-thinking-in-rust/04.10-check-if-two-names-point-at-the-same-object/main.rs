// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.10 Testing Object Identity
// Prints exactly what same_object.py prints. The Watch out claim is checked
// with assertions, which print nothing when they pass.

// Code 4.10.2
use std::ptr;

fn main() {
    let price = 2.5;
    // a reference: a second way to reach the same number
    let also = &price;
    // a separate number with an equal value
    let other = 2.5;

    if price == other {
        println!("price and other hold equal values");
    }
    if ptr::eq(&price, also) {
        println!("price and also are the same object");
    }
    if !ptr::eq(&price, &other) {
        println!("price and other are different objects");
    }

    // Watch out: == on two references compares the values behind them
    assert!(also == &other);
    assert!(!ptr::eq(also, &other));
}
