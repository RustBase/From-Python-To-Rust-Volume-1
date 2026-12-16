// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.10 Counting Loops
// Prints exactly what for_range.py prints. The Watch out claims are checked
// with assertions, which print nothing when they pass.

// Code 2.10.2
fn main() {
    let count = 3;

    // 0, 1, 2
    for seat in 0..count {
        println!("    seat {seat}");
    }

    // 1, 2, 3
    for lap in 1..=count {
        println!("    lap {lap} of {count}");
    }

    // twice, the number is not used
    for _ in 0..2 {
        println!("    hip hip hooray");
    }

    checks();
}

fn checks() {
    // Code 2.10.3: the six forms of a range, each a value of its own type
    let _: std::ops::Range<i32> = 1..2;
    let _: std::ops::RangeFrom<i32> = 3..;
    let _: std::ops::RangeTo<i32> = ..4;
    let _: std::ops::RangeFull = ..;
    let _: std::ops::RangeInclusive<i32> = 5..=6;
    let _: std::ops::RangeToInclusive<i32> = ..=7;

    // a range without an end loops until a break stops it
    let mut sum = 0;
    for seat in 3.. {
        sum += seat;
        if seat == 5 {
            break;
        }
    }
    assert_eq!(sum, 12);

    // Watch out: a range that ends before it starts is empty
    let mut iterations = 0;
    for _ in 5..0 {
        iterations += 1;
    }
    assert_eq!(iterations, 0);

    // Watch out: the end is read once, before the loop starts
    let mut limit = 3;
    let mut turns = 0;
    for _ in 0..limit {
        limit += 1;
        turns += 1;
    }
    assert_eq!((turns, limit), (3, 6));
}
