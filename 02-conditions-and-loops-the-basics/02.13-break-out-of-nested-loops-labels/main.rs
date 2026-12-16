// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.13 Breaking out of Nested Loops
// Prints the same result as nested_break.py. Python needs two breaks where Rust
// needs one, so the lines about the break differ. The claims about a plain break
// and about continue with a label are checked with assertions, which print
// nothing when they pass.

// Code 2.13.2
fn main() {
    // true means the seat is taken
    let seats = [
        [true, true, true],
        [true, false, true],
        [false, true, true],
    ];
    let mut checked = 0;

    'rows: for row in 0..3 {
        for seat in 0..3 {
            checked += 1;
            if !seats[row][seat] {
                println!("        row {row}, seat {seat}: free, break 'rows");
                // leave both loops at once
                break 'rows;
            }
            println!("        row {row}, seat {seat}: taken");
        }
    }

    println!("checked {checked} seats");

    checks(seats);
}

fn checks(seats: [[bool; 3]; 3]) {
    // note 3: a plain break leaves only the inner loop
    let mut checked_plain = 0;
    for row in 0..3 {
        for seat in 0..3 {
            checked_plain += 1;
            if !seats[row][seat] {
                break;
            }
        }
    }
    assert_eq!(checked_plain, 6);

    // continue with a label starts the next iteration of the outer loop
    let mut rows_with_space = 0;
    'rows: for row in 0..3 {
        for seat in 0..3 {
            if !seats[row][seat] {
                rows_with_space += 1;
                continue 'rows;
            }
        }
    }
    assert_eq!(rows_with_space, 2);
}
