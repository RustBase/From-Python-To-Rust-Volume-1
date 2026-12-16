// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.6 Returning an Optional Value
// Prints exactly what return_none.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 7.6.2
fn discount_for(code: &str) -> Option<f64> {
    match code {
        // With the return type Option<T>, wrap a present value in Some(value)
        "WELCOME" => Some(7.5),
        "STAFF" => Some(12.5),
        // any other code: the missing case is written out
        _ => None,
    }
}

fn main() {
    for (index, code) in ["WELCOME", "SUMMER"].into_iter().enumerate() {
        match discount_for(code) {
            Some(percent) => {
                println!("    coupon {index}: {code}, {percent} percent off");
            }
            None => println!("    coupon {index}: {code}, no such coupon"),
        }
    }

    assert_eq!(discount_for("STAFF"), Some(12.5));
    // Watch out: a zero that was found is still a value
    assert!(Some(0.0).is_some());
    // Watch out: the standard library returns None where Python returns -1
    assert_eq!("web".find(':'), None);
    assert_eq!("web:8080".find(':'), Some(3));
}
