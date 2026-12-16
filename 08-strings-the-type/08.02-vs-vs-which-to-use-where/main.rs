// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.2 Owned Strings and String Slices
// Prints exactly what string_types.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

use std::mem::size_of;

// Code 8.2.2
// reads the name, returns new text
fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

fn main() {
    // a literal is a &str: read-only text
    let name: &str = "John";
    // a String is read-write text: with mut, we can extend it
    let mut full: String = format!("{name} Smith");
    full.push_str(", PhD");

    println!("{}", greet(name));
    println!("{}", greet(&full));
    // image: a &str is a pointer and a length, a String adds a capacity
    assert_eq!(size_of::<&str>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<String>(), 3 * size_of::<usize>());
    assert_eq!(name.len(), 4);
    assert!(full.capacity() >= full.len());
    // Takeaway 4: a borrowed String is accepted where a &str is expected
    let from_string: &str = &full;
    assert_eq!(greet(from_string), greet(full.as_str()));
}
