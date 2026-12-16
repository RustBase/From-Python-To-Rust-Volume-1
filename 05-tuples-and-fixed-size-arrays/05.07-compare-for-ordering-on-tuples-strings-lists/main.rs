// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.7 Ordering Comparisons
// Prints exactly what ordering.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 5.7.2
use std::cmp::{max, min};

fn main() {
    let installed = (1, 9, 4);
    let latest = (1, 10, 0);
    let previous = (1, 8, 7);
    let required = (1, 9, 4);

    // less than
    if installed < latest {
        println!("update available: {latest:?}");
    }

    // equal to
    if installed == required {
        println!("matches the required version {required:?}");
    }

    // greater than
    if installed > previous {
        println!("newer than {previous:?}");
    }
    println!("older version: {:?}", min(installed, latest));
    println!("later release date: {:?}", max([2026, 11, 2], [2026, 11, 14]));

    // Watch out: text is ordered by code point, capitals first
    assert!("Zoe" < "adam");
    // Watch out: floating-point numbers have a max method of their own
    assert_eq!(1.5_f64.max(2.0), 2.0);
}
