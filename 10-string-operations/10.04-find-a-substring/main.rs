// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.4 Searching Within a String
// Prints exactly what find_substring.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 10.4.4
fn find_positions() {
    let line = "2026-11-03 ERROR disk full";

    for (index, word) in ["ERROR", "WARN"].into_iter().enumerate() {
        match line.find(word) {
            Some(pos) => {
                let rest = &line[pos..];
                println!("    word {index}: {word} at {pos}, then {rest}");
            }
            None => println!("    word {index}: {word} not found"),
        }
    }

    let path = "logs/2026/app.log";
    match path.rfind('/') {
        Some(slash) => println!("file: {}", &path[slash + 1..]),
        None => println!("file: {path}"),
    }
}

// Code 10.4.6
fn count_matches() {
    let text = "the cat sat on the mat with the hat";

    let the_count = text.matches("the").count();
    let at_count = text.matches("at").count();
    let ana_count = "banana".matches("ana").count();

    println!("the: {the_count}");
    println!("at: {at_count}");
    println!("ana in banana: {ana_count}");
}

// Code 10.4.2
fn main() {
    let lines = [
        "draft: check the fan",
        "2026-11-03 ERROR disk full",
        "2026-11-04 backup done",
    ];

    for (index, line) in lines.into_iter().enumerate() {
        if line.starts_with("draft") {
            println!("    line {index}: skip, {line}");
        } else if line.contains("ERROR") {
            println!("    line {index}: alert, {line}");
        } else if line.ends_with("done") {
            println!("    line {index}: ok, {line}");
        }
    }

    find_positions();
    count_matches();

    // Takeaway: the_count tests are case-sensitive
    let line = "2026-11-03 ERROR disk full";
    assert!(!line.contains("error"));
    assert_eq!(line.find("error"), None);
    // Takeaway: the_count empty string is in every string
    assert!(line.contains(""));

    // Takeaway: find and rfind give the_count first and the_count last match, counted from the_count left
    let path = "logs/2026/app.log";
    assert_eq!(path.find('/'), Some(4));
    assert_eq!(path.rfind('/'), Some(9));

    // Watch out: a set of chars means any one of them
    assert!(".notes".starts_with(['.', '_']));
    assert!("_notes".starts_with(['.', '_']));
    // Watch out: one test per alternative for several endings
    let name = "notes.md";
    assert!(name.ends_with(".txt") || name.ends_with(".md"));

    // Watch out: a String needle is lent with &
    let needle = String::from("ERROR");
    assert!(line.contains(&needle));

    // Watch out: byte positions, not character positions
    let japanese = "日本 ERROR";
    assert_eq!(japanese.find("ERROR"), Some(7));
    assert_eq!(&japanese[7..], "ERROR");
    assert_eq!(japanese[..7].chars().count(), 3);

    // Watch out: matches do not overlap, as in Python
    assert_eq!("aaaa".matches("aa").count(), 2);
    assert_eq!("banana".matches("ana").count(), 1);
    // Watch out: substrings, not words
    assert_eq!("the other theme".matches("the").count(), 3);
    // a char pattern counts too
    assert_eq!("the cat sat on the mat with the hat".matches(' ').count(), 8);
}
