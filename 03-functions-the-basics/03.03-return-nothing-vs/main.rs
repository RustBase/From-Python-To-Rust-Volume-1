// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.3 Functions Without a Return Value
// Prints exactly what return_nothing.py prints. The claim that the function
// returns the unit value is checked with an assertion, which prints nothing
// when it passes.

// Code 3.3.2
// no arrow and no return type: the function returns nothing
fn log_event(level: &str, message: &str) {
    if message.is_empty() {
        // nothing to log
        return;
    }
    println!("[{level}] {message}");
}

fn main() {
    log_event("INFO", "started");
    log_event("WARN", "");
    log_event("WARN", "disk at 91%");

    // the call has the value ()
    let result = log_event("INFO", "");
    assert_eq!(result, ());
}
