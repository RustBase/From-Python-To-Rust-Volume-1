// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.8 Iterating over a Collection
// Prints exactly what for_three_kinds.py prints. The Watch out claim is checked
// with an assertion, which prints nothing when it passes.

// Code 5.8.2
fn main() {
    let items =
        [String::from("apples"), String::from("bread"), String::from("milk")];
    let mut prices = [120, 250, 99];

    // borrow each item to read it
    for item in &items {
        println!("    item: {item}");
    }

    // borrow each price to change it
    for price in &mut prices {
        *price += 10;
    }
    println!("updated prices: {prices:?}");

    // take each item: the array is used up
    let mut longest = String::new();
    for item in items {
        if item.len() > longest.len() {
            longest = item;
        }
    }
    println!("longest: {longest}");

    // Watch out: changing a copy of each number changes nothing in the array
    let copies = [1, 2, 3];
    let mut last_seen = 0;
    for mut p in copies {
        p += 10;
        last_seen = p;
    }
    assert_eq!(last_seen, 13);
    assert_eq!(copies, [1, 2, 3]);
}
