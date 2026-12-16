// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.6 String Length
// Prints exactly what string_length.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.6.2
fn main() {
    let words = ["tea", "日本", "𠮷"];

    for (index, word) in words.into_iter().enumerate() {
        // characters: walk the text and count them
        let char_count = word.chars().count();
        // bytes: the stored size of the UTF-8 text
        let byte_count = word.len();
        println!(
            "    word {index}: {word}, chars {char_count}, bytes {byte_count}"
        );
    }

    // Opening: a character takes one to four bytes
    assert_eq!("t".len(), 1);
    assert_eq!("é".len(), 2);
    assert_eq!("日".len(), 3);
    assert_eq!("𠮷".len(), 4);
    // Takeaway: len is the length of the UTF-8 bytes
    assert_eq!("日本".len(), "日本".as_bytes().len());
    // Takeaway: for ASCII text the two counts agree
    assert!("tea".is_ascii());
    assert_eq!("tea".len(), "tea".chars().count());
    // Takeaway: both counts are usize
    let n: usize = "日本".len();
    let c: usize = "日本".chars().count();
    assert_eq!((n, c), (6, 2));
    // Watch out: a byte limit of 20 holds 6 such characters, not 20
    let name = "日本語日本語日";
    assert_eq!(name.chars().count(), 7);
    assert!(name.len() > 20);
    assert!("日本語日本語".len() <= 20);
    // Watch out: is_empty() for an empty string
    assert!("".is_empty());
    // Watch out: one letter on screen may be two chars
    let ga = "か\u{3099}";
    assert_eq!(ga.chars().count(), 2);
    assert_eq!(ga.len(), 6);
}
