// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.8 Copy Types and Move Types
// Prints exactly what copy_or_move.py prints. The claims from the Takeaways and
// Watch out are checked with assertions, which print nothing when they pass.

// Code 4.8.2
fn main() {
    // an integer is Copy: copy gets its own 5
    let original = 5;
    let mut copy = original;
    copy += 1;
    println!("original = {original}, copy = {copy}");

    // a String moves, so we ask for a copy
    let label = String::from("origin");
    let tag = label.clone();
    println!("label = {label}, tag = {tag}");

    checks();
}

fn double(n: i32) -> i32 {
    n * 2
}

fn checks() {
    // Takeaway 3: a number passed to a function is copied, the caller keeps its own
    let n = 4;
    assert_eq!(double(n), 8);
    assert_eq!(n, 4);

    // Takeaway 4: text in quotes is a shared reference, and references are Copy
    let word = "origin";
    let other = word;
    assert_eq!(word, other);

    // floats, bool and char are Copy too
    let rate = 2.5;
    let same = rate;
    let paid = true;
    let also_paid = paid;
    let initial = 'R';
    let same_initial = initial;
    assert!(rate == same && paid == also_paid && initial == same_initial);

    // Watch out: a pair of numbers is Copy
    let pair = (1, 2);
    let other_pair = pair;
    assert_eq!(pair, other_pair);
}
