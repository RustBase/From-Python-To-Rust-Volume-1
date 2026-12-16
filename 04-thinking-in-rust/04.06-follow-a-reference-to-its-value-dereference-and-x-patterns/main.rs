// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.6 Dereferencing a Reference
// Prints exactly what deref.py prints. The claims from the Takeaways and Watch
// out are checked with assertions, which print nothing when they pass.

// Code 4.6.2
fn add_bonus(total: &mut i32, bonus: i32) {
    // write through the reference
    *total += bonus;
}

fn main() {
    let mut total = 40;
    add_bonus(&mut total, 5);
    println!("total: {total}");

    let score = 72;
    let score_ref = &score;
    // read through the reference: copy is an i32 of our own
    let copy = *score_ref;
    println!("copy: {copy}");

    // Takeaway 3: printing follows the reference
    assert_eq!(format!("{score_ref}"), "72");
    // Watch out: compare like with like
    assert!(*score_ref == 72);
}
