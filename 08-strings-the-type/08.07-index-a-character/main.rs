// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.7 Indexing a Character
// Prints exactly what index_char.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.7.2
fn main() {
    let word = "日本語";

    for (index, position) in [0, 2, 5].into_iter().enumerate() {
        // nth walks from the start of the text to the position
        match word.chars().nth(position) {
            Some(ch) => {
                println!("    try {index}: position {position} is {ch}");
            }
            None => {
                println!("    try {index}: position {position}, no character");
            }
        }
    }

    // Takeaway: nth gives an Option<char>
    let found: Option<char> = word.chars().nth(1);
    assert_eq!(found, Some('本'));
    assert_eq!(word.chars().nth(5), None);
    // Takeaway: the last character, Python's word[-1]
    assert_eq!(word.chars().last(), Some('語'));
    // Watch out: each character of the word takes three bytes
    assert_eq!(word.len(), 9);
    // Watch out: a byte range must not cut a character
    assert!(!word.is_char_boundary(1));
    assert_eq!(word.get(0..1), None);
    assert_eq!(&word[0..3], "日");
    // Watch out: the result is a char, not a one-letter string
    assert_eq!('日'.to_string(), "日");
}
