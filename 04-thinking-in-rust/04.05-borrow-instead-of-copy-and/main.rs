// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.5 Borrowing Instead of Moving
// Prints exactly what borrow.py prints. The Watch out claim about a borrow
// that has ended is checked with an assertion, which prints nothing when it
// passes.

// Code 4.5.2
// a shared reference: the function may read the text
fn broadcast(text: &String) {
    println!("title: {text}");
}

// a mutable reference: the function may change the caller's text
fn add_mark(text: &mut String) {
    text.push_str("!");
}

fn main() {
    let mut title = String::from("Rust basics");

    broadcast(&title);
    add_mark(&mut title);
    broadcast(&title);

    // Watch out: a shared borrow that is used before the change has ended by then
    let view = &title;
    assert_eq!(view, "Rust basics!");
    add_mark(&mut title);
    assert_eq!(title, "Rust basics!!");

    // any number of shared references at the same time
    let a = &title;
    let b = &title;
    assert_eq!(a, b);
}
