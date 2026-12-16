// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.4 Pattern Matching in Place of Conditional Chains
// Prints exactly what match_chain.py prints. The other codes are checked with
// assertions, which print nothing when they pass.

// Code 2.4.2
fn main() {
    // declare code, inferred as i32 type
    let code = 302;

    // text gets the result of the arm that fits
    let text = match code {
        200 => "OK",
        301 | 302 => "redirect",
        404 => "not found",
        _ => "something else",
    };

    println!("code {code}: {text}");

    checks();
}

fn describe(code: i32) -> &'static str {
    match code {
        200 => "OK",
        301 | 302 => "redirect",
        404 => "not found",
        _ => "something else",
    }
}

fn checks() {
    assert_eq!(describe(200), "OK");
    assert_eq!(describe(301), "redirect");
    assert_eq!(describe(404), "not found");
    assert_eq!(describe(418), "something else");
}
