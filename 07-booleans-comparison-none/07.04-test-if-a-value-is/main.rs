// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.4 Testing for a Missing Value
// Prints exactly what is_none.py prints. The Watch out claims are checked with
// assertions, which print nothing when they pass.

// Code 7.4.2
fn main() {
    // an address that is present is wrapped in Some
    let contacts = [
        ("Ana", Some("ana@example.com")),
        ("Ben", None),
        ("Cy", Some("cy@example.org")),
    ];

    for (index, (name, email)) in contacts.into_iter().enumerate() {
        if email.is_none() {
            println!("    contact {index}: {name}, no email on file");
        } else {
            println!("    contact {index}: {name}, has an email");
        }
        // Watch out: the comparison gives the same answer
        assert_eq!(email == None, email.is_none());
        assert_eq!(email.is_some(), !email.is_none());
    }

    // Watch out: present but empty is still present
    assert!(Some("").is_some());
    assert!(Some(0).is_some());
    // Watch out: a None on its own needs a type
    let phone: Option<&str> = None;
    assert!(phone.is_none());
}
