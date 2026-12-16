// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.14 Six Common Compiler Errors
// The corrected version of five of the six. Prints exactly what
// six_compiler_errors.py prints. The fix for E0106 is checked with assertions,
// which print nothing when they pass.

// Code 4.14.2
fn main() {
    let mut title = String::from("Dune");

    // E0382: `let backup = title;` moved the text, a borrow does not
    let backup = &title;
    println!("backup: {backup}, title: {title}");

    // E0502: the shared borrow is used before the change, not after it
    let view = &title;
    println!("view: {view}");
    title.push_str(" II");

    // E0499: the first mutable borrow ends before the second begins
    let first = &mut title;
    first.push_str("!");
    let second = &mut title;
    second.push_str("?");
    println!("changed: {title}");

    // E0308: `let pages: i32 = "300";` put a string literal in an i32
    let pages: i32 = 300;
    // E0277: `20 + 2.5` mixed an integer with a floating-point number
    let total = 20.0 + 2.5;
    println!("pages: {pages}, total: {total}");

    // Takeaway 6, E0106: returning an owned String avoids the question
    assert_eq!(longer("Dune", "Walden"), "Walden");
    assert_eq!(longer("Dune", "Emma"), "Dune");
}

fn longer(a: &str, b: &str) -> String {
    if a.len() >= b.len() {
        a.to_string()
    } else {
        b.to_string()
    }
}
