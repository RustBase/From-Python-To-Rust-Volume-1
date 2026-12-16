// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.1 Testing for an Empty Collection
// Prints exactly what is_empty.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 7.1.2
fn main() {
    // a Vec is created with the vec! macro, or empty with Vec::new()
    let inbox = vec!["Reset password", "Refund order 118"];
    let drafts: Vec<&str> = Vec::new();
    let search = "";

    // "has something in it" is "not empty"
    if !inbox.is_empty() {
        println!("inbox: {} to answer", inbox.len());
    } else {
        println!("inbox: nothing to answer");
    }

    if drafts.is_empty() {
        println!("drafts: none");
    }

    // text has the same method
    if search.is_empty() {
        println!("search: showing every ticket");
    }
    // opening: is_empty gives the same answer as a length of zero
    assert_eq!(inbox.len() == 0, inbox.is_empty());
    assert_eq!(drafts.len() == 0, drafts.is_empty());
    // Takeaway: an array and a HashMap have the method too
    assert!(![1, 2, 3].is_empty());
    let stock: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    assert!(stock.is_empty());
    // Watch out: empty is not the same as missing
    let missing: Option<Vec<&str>> = None;
    let present: Option<Vec<&str>> = Some(Vec::new());
    assert!(missing.is_none() && present.is_some());
    // Watch out: text made of spaces is not empty
    assert!(!"  ".is_empty());
    assert!("  ".trim().is_empty());
}
