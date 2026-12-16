// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.8 Classifying Characters
// Prints exactly what character_classes.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 10.8.4, as a function so that one program runs all the pairs
fn whole_text() {
    for (index, code) in ["94016", "9401b", "94 16"].into_iter().enumerate() {
        if code.chars().all(|ch| ch.is_ascii_digit()) {
            println!("    code {index}: {code}, digits only");
        } else {
            println!("    code {index}: {code}, not digits only");
        }
    }
}

// Code 10.8.6, as a function as well
fn is_a_number() {
    for (index, text) in ["42", "-7", "3.5", "abc"].into_iter().enumerate() {
        let kind = if text.parse::<i64>().is_ok() {
            "whole number"
        } else {
            "not a whole number"
        };
        println!("    text {index}: {text}, {kind}");
    }
}

// Code 10.8.2
fn main() {
    for (index, ch) in "Ab7 日７-".chars().enumerate() {
        let kind = if ch.is_uppercase() {
            "upper-case letter"
        } else if ch.is_alphabetic() {
            "letter"
        } else if ch.is_numeric() {
            "digit"
        } else if ch.is_whitespace() {
            "white space"
        } else {
            "other"
        };
        println!("    char {index}: [{ch}] {kind}");
    }

    whole_text();
    is_a_number();

    // Takeaway 5: -7 parses, and fails the all test
    assert!(!"-7".chars().all(|ch| ch.is_ascii_digit()));
    // Watch out: all is true on an empty text
    assert!("".chars().all(|ch| ch.is_ascii_digit()));
    let empty = "";
    assert!(!(!empty.is_empty() && empty.chars().all(|ch| ch.is_ascii_digit())));
    // Watch out: digits beyond ASCII
    assert!('７'.is_numeric());
    assert!(!'７'.is_ascii_digit());
    assert!("７".parse::<i64>().is_err());
    // Watch out: is_numeric is not isdigit
    assert!('½'.is_numeric());
    assert!(!'一'.is_numeric());
    // Watch out: isupper on a whole text
    assert!(!"ABC1".chars().all(|ch| ch.is_uppercase()));
    // Watch out: parse is stricter about spaces and underscores
    assert!(" 7".parse::<i64>().is_err());
    assert!("1_000".parse::<i64>().is_err());
    assert_eq!(" 7".trim().parse::<i64>(), Ok(7));
    // Watch out: the number type is part of the question
    assert!("99999999999999999999".parse::<i64>().is_err());
}
