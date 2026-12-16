// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.10 Returning Multiple Values
// Prints exactly what return_multiple.py prints. The Takeaways claim is checked
// with an assertion, which prints nothing when it passes.

// Code 5.10.2
// the result is a tuple of three u32 values
fn split_duration(seconds: u32) -> (u32, u32, u32) {
    (seconds / 3600, (seconds % 3600) / 60, seconds % 60)
}

fn main() {
    // a name for every part
    let (hours, minutes, secs) = split_duration(3725);
    println!("duration: {hours}h {minutes}m {secs}s");

    // the tuple as one value
    let parts = split_duration(3725);
    println!("parts: {parts:?}");

    // only the first part
    let (hours, _, _) = split_duration(8130);
    println!("hours only: {hours}h");

    // Takeaway 3: the hours of the whole tuple
    assert_eq!(parts.0, 1);
}
