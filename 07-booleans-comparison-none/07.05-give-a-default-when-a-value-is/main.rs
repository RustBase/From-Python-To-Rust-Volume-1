// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 7.5 Supplying a Default for a Missing Value
// Prints exactly what default_none.py prints. The Watch out claims are
// checked with assertions, which print nothing when they pass.

fn load_default(calls: &mut u32) -> u32 {
    *calls += 1;
    30
}

// Code 7.5.2
fn main() {
    let nickname: Option<&str> = None;
    let username: Option<&str> = Some("ana_k");
    // zero was set on purpose: do not wait
    let timeout: Option<u32> = Some(0);
    let retries: Option<u32> = None;

    let name = nickname.unwrap_or("guest");
    // the first of the two that is present, then the default
    let handle = nickname.or(username).unwrap_or("guest");
    let wait = timeout.unwrap_or(30);
    let tries = retries.unwrap_or(3);

    println!("name: {name}");
    println!("handle: {handle}");
    println!("wait: {wait}");
    println!("tries: {tries}");

    // Watch out: only None is replaced
    assert_eq!(Some("").unwrap_or("guest"), "");
    // Watch out: the default is worked out every time
    let mut calls = 0;
    assert_eq!(timeout.unwrap_or(load_default(&mut calls)), 0);
    assert_eq!(calls, 1);
    assert_eq!(timeout.unwrap_or_else(|| load_default(&mut calls)), 0);
    assert_eq!(calls, 1);
}
