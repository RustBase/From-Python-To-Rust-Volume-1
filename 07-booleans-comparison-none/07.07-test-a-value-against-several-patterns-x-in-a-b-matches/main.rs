// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.7 Matching a Value Against Several Patterns
// Prints what matches_any.py prints, except that Rust writes true and false in
// lower case. The Watch out claims are checked with assertions.

// Code 7.7.2
fn main() {
    let code = 302;
    let is_redirect = matches!(code, 301 | 302 | 307 | 308);
    let is_success = matches!(code, 200..=299);

    // A range with a match guard (extra condition)
    let status = 404;
    let is_other_client_error = matches!(status, 400..=499 if status != 404);

    let letter = 'e';
    let is_vowel = matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u');

    println!("redirect: {is_redirect}");
    println!("success: {is_success}");
    println!("other client error: {is_other_client_error}");
    println!("vowel: {is_vowel}");

    // Watch out: values known only at run time need contains
    let retry_on = [429, 502, 503];
    assert!(!retry_on.contains(&code));
    // Watch out: one match with three arms
    let kind = match code {
        301 | 302 | 307 | 308 => "redirect",
        200..=299 => "success",
        _ => "other",
    };
    assert_eq!(kind, "redirect");
    assert!(matches!(410, 400..=499 if 410 != 404));
}
