// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.4 Ignoring a Value
// Prints exactly what ignore_a_value.py prints. The claims from the Takeaways
// are checked with assertions, which print nothing when they pass.

// Code 3.4.2
// the region is no longer used, but callers still pass it
fn shipping_fee(total: i32, _region: &str) -> i32 {
    if total >= 50 {
        return 0;
    }
    5
}

fn send_ping() -> u16 {
    println!("ping");
    200
}

fn main() {
    println!("fee: {}", shipping_fee(20, "north"));

    // the status code is not needed
    let _ = send_ping();

    checks();
}

// Takeaway 3: a name that begins with an underscore is still a variable
fn region_length(_region: &str) -> usize {
    _region.len()
}

// Takeaway 3: ignored parameters in the first and the middle position
fn last_of_three(_first: i32, _middle: i32, last: i32) -> i32 {
    last
}

// Takeaway 4: a parameter written as a bare underscore
fn flat_fee(total: i32, _: &str) -> i32 {
    if total >= 50 { 0 } else { 5 }
}

fn checks() {
    assert_eq!(last_of_three(1, 2, 3), 3);
    assert_eq!(flat_fee(20, "north"), 5);
    assert_eq!(shipping_fee(60, "south"), 0);
    assert_eq!(region_length("north"), 5);

    // Takeaway 4: the bare underscore skips a field of a tuple
    let (name, _, age) = ("Ada", "London", 36);
    assert_eq!((name, age), ("Ada", 36));
}
