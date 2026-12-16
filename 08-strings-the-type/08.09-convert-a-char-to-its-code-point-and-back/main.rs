// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.9 Characters and Code Points
// Prints exactly what ord_chr.py prints. The opening, Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.9.2
fn main() {
    let name = "RUST";
    // from characters to code points
    for (index, ch) in name.chars().enumerate() {
        let code = ch as u32;
        println!("    char {index}: {ch} is {code}");
    }

    // from code points to a string
    let codes = [82, 85, 83, 84];
    let mut word = String::new();
    for (index, code) in codes.into_iter().enumerate() {
        // not every number is a character, so the result is an Option
        match char::from_u32(code) {
            Some(ch) => word.push(ch),
            None => println!("    code {index}: {code} is not a code point"),
        }
    }
    println!("from code points: {word}");
    // opening and Takeaway 5
    assert_eq!('A' as u32, 65);
    assert_eq!('é' as u32, 233);
    assert_eq!('あ' as u32, 12354);
    assert_eq!(char::from_u32(12354), Some('あ'));
    // Watch out: only a u8 can be cast straight to a char
    assert_eq!(65_u8 as char, 'A');
    // Watch out: not every number is a code point
    assert_eq!(char::from_u32(0x110000), None);
    assert_eq!(char::from_u32(0x10FFFF), Some(char::MAX));
    assert_eq!(char::from_u32(0xD800), None);
    assert_eq!(char::from_u32(0xDFFF), None);
    // Watch out: the code point of a digit is not its value
    assert_eq!('7' as u32, 55);
    assert_eq!('7'.to_digit(10), Some(7));
}
