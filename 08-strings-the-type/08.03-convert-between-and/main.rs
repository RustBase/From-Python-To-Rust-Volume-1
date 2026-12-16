// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.3 Converting Between Owned Strings and String Slices
// Prints exactly what string_and_str.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.3.2
fn broadcast(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    // &str to String: the literal is copied into a String
    let mut owner: String = "John".to_string();
    let partner: String = String::from("Mary");
    // a String can be extended
    owner.push_str(" Smith");

    // String to &str: a read-only view, nothing is copied
    let view: &str = &owner;
    println!("view: {}", broadcast(view));
    println!("partner: {}", broadcast(partner.as_str()));
    println!("originals: {owner} and {partner}");
    // Takeaway 3: the view reaches the same text, nothing is copied
    assert_eq!(view.as_ptr(), owner.as_ptr());
    // Takeaway 6: two more calls give the same String
    let a = "John".to_owned();
    let b: String = "John".into();
    assert_eq!(a, b);
    assert_eq!(a, String::from("John"));
    // Watch out: match on a String goes through as_str()
    let kind = match owner.as_str() {
        "John Smith" => "owner",
        _ => "unknown",
    };
    assert_eq!(kind, "owner");
    // Watch out: comparing needs no conversion
    assert!(owner == "John Smith");
    assert!("Mary" == partner);
}
