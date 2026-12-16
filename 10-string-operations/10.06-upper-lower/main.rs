// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.6 Changing Case
// Prints exactly what upper_lower.py prints. The Takeaway and Watch out claims
// are checked with assertions, which print nothing when they pass.

// Code 10.6.4, as a function so that one program runs both pairs
fn compare() {
    let expected = "yes";
    let extension = "PNG";

    for (index, answer) in ["Yes", "YES", "no"].into_iter().enumerate() {
        if answer.to_lowercase() == expected.to_lowercase() {
            println!("    answer {index}: {answer}, agreed");
        } else {
            println!("    answer {index}: {answer}, declined");
        }
    }

    // ASCII text: compare without building new strings
    let kind = if extension.eq_ignore_ascii_case("png") {
        "image"
    } else {
        "other"
    };
    println!("extension {extension}: {kind}");
}

// Code 10.6.2
fn main() {
    let email = "Mary@Example.COM";
    let country = "gb";

    let stored = email.to_lowercase();
    let shown = country.to_uppercase();

    println!("stored: {stored}");
    println!("shown: {shown}");
    println!("email: {email}");

    compare();

    // Takeaway 2: the Unicode case rules
    assert_eq!("café".to_uppercase(), "CAFÉ");
    // Watch out: the length can change
    assert_eq!("straße".to_uppercase(), "STRASSE");
    assert_eq!("straße".chars().count(), 6);
    assert_eq!("straße".to_uppercase().chars().count(), 7);
    // Watch out: not a round trip
    assert_eq!("straße".to_uppercase().to_lowercase(), "strasse");
    // Watch out: eq_ignore_ascii_case folds A to Z only
    assert!(!"ÉCOLE".eq_ignore_ascii_case("école"));
    assert_eq!("ÉCOLE".to_lowercase(), "école".to_lowercase());
    // Watch out: to_lowercase is lower, not casefold
    assert_ne!("Straße".to_lowercase(), "STRASSE".to_lowercase());
    // Watch out: on a char, the result is an iterator
    assert_eq!('ß'.to_uppercase().to_string(), "SS");
    // Watch out: no locale
    assert_eq!("i".to_uppercase(), "I");
    // Watch out: case does not touch accents
    assert_ne!("cafe\u{301}".to_lowercase(), "caf\u{e9}".to_lowercase());
}
