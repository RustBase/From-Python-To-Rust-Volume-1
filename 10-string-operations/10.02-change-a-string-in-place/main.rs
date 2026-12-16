// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.2 Modifying a String in Place
// Prints exactly what mutate_string.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 10.2.4
fn insert_and_cut() {
    let mut status = String::from("disk full!");

    status.insert_str(0, "WARN: ");
    println!("status: {status}");

    // pop gives Some(last character), or None on an empty string
    match status.pop() {
        Some(last) => println!("removed: {last}"),
        None => println!("removed: nothing"),
    }
    println!("status: {status}");

    // keep the first 4 bytes
    status.truncate(4);
    println!("status: {status}");

    status.clear();
    println!("length: {}", status.len());
}

// Code 10.2.2
fn main() {
    let items = ["tea", "milk", "rice"];

    let mut report = String::from("Shopping list");
    report.push(':');
    for item in items {
        report.push('\n');
        report.push_str("- ");
        report.push_str(item);
    }

    println!("{report}");

    insert_and_cut();

    // Takeaway: push_str and push grow the same String
    assert_eq!(report, "Shopping list:\n- tea\n- milk\n- rice");

    // Takeaway: clear empties the String and keeps its memory
    let mut log = String::from("disk full");
    let room = log.capacity();
    log.clear();
    assert_eq!(log.len(), 0);
    assert_eq!(log.capacity(), room);

    // Watch out: pop on an empty String gives None
    let mut empty = String::new();
    assert_eq!(empty.pop(), None);
    let mut word = String::from("full!");
    assert_eq!(word.pop(), Some('!'));
    assert_eq!(word, "full");

    // Watch out: += is push_str, and its right side is a &str
    let mut line = String::from("- ");
    line += "tea";
    line += &format!(", {} bags", 3);
    assert_eq!(line, "- tea, 3 bags");

    // Watch out: positions count bytes; 4 is inside the second character
    let japan = String::from("日本語");
    assert!(!japan.is_char_boundary(4));
    assert!(japan.is_char_boundary(3));
    let mut cut = japan.clone();
    cut.truncate(3);
    assert_eq!(cut, "日");
    let mut put = japan.clone();
    put.insert_str(3, "x");
    assert_eq!(put, "日x本語");
}
