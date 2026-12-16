// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.1 Joining and Repeating Strings
// Prints exactly what concatenate.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 10.1.4
fn repeat_rule() {
    let title = "Monthly report";

    let underline = "=".repeat(title.len());
    let rule = "-".repeat(40);

    println!("{title}");
    println!("{underline}");
    println!("{rule}");
}

// Code 10.1.2
fn main() {
    let first = "John";
    let last = "Smith";
    let city = "London";
    let room = 7;

    // + wants a String on its left and a &str on its right
    let full = first.to_string() + " " + last;
    let label = format!("{full}, {city}");
    let door = format!("Room {room}");

    println!("full: {full}");
    println!("label: {label}");
    println!("door: {door}");

    repeat_rule();

    // Takeaway: to_string copies the literal, so first is still usable
    assert_eq!(first, "John");
    assert_eq!(full, "John Smith");
    // Takeaway: format! only reads its inputs, so full is still usable
    assert_eq!(label, "John Smith, London");
    assert_eq!(full.len(), 10);
    // Takeaway: format! gives the same text as +
    assert_eq!(format!("{first} {last}"), full);

    // Watch out: a String on the right of + is lent with &
    let given = String::from("John ");
    let family = String::from("Smith");
    let sum = given + &family;
    assert_eq!(sum, full);
    assert_eq!(family, "Smith");

    // Watch out: + moves its left side; clone keeps the original
    let owner = String::from("John");
    let copy = owner.clone() + " Smith";
    assert_eq!(copy, full);
    assert_eq!(owner, "John");

    // Watch out: a growing String with push_str gives the same text
    let mut built = String::new();
    for piece in [first, " ", last] {
        built.push_str(piece);
    }
    assert_eq!(built, full);

    // Takeaway: repeat with 0 gives an empty string, as "-" * 0 does
    assert_eq!("-".repeat(0), "");
    assert_eq!("ab".repeat(3), "ababab");

    // Watch out: a negative count, treated as zero as in Python
    let width: i32 = -3;
    assert_eq!("-".repeat(usize::try_from(width).unwrap_or(0)), "");
    let width: i32 = 3;
    assert_eq!("-".repeat(usize::try_from(width).unwrap_or(0)), "---");

    // Watch out: len counts bytes, chars().count() counts characters
    let japan = "日本";
    assert_eq!("=".repeat(japan.len()).len(), 6);
    assert_eq!("=".repeat(japan.chars().count()).len(), 2);
}
