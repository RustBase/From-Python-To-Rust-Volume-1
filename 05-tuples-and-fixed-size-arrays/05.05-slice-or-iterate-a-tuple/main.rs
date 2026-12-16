// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.5 Slicing and Iterating a Tuple
// Prints what slice_or_iterate.py prints, except that the slice shows as
// [20, 30] where Python's tuple slice shows (20, 30). The Takeaways claim
// about an array written from the start is checked with an assertion, which
// prints nothing when it passes.

// Code 5.5.2
fn main() {
    let point = (10, 20, 30);
    // turn the tuple into an array of three i32 values
    let values: [i32; 3] = point.into();

    for (index, value) in values.into_iter().enumerate() {
        println!("    reading {index}: {value}");
    }

    println!("after the first: {:?}", &values[1..]);
    println!("count: {}", values.len());
    let found = if values.contains(&20) { "found" } else { "missing" };
    println!("search for 20: {found}");

    // Takeaway 5: the same array written from the start
    assert_eq!(values, [10, 20, 30]);
}
