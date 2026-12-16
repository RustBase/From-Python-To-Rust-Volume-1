// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.3 Nested Unpacking and Ignored Fields
// Prints exactly what nested_unpacking.py prints.

// Code 5.3.2
fn main() {
    let place = ("Oslo", (59.91, 10.75), "NO", 709000);

    // the parentheses follow the data, and _ skips the country code
    let (city, (lat, lon), _, population) = place;
    println!("{city}: lat {lat}, lon {lon}, population {population}");

    // both ends, and the two dots skip the middle
    let (first, .., last) = place;
    println!("first: {first}, last: {last}");

    // Watch out: one pair of dots in each tuple pattern, nested ones included
    let (name, (lat, ..), ..) = place;
    assert_eq!((name, lat), (first, 59.91));
}
