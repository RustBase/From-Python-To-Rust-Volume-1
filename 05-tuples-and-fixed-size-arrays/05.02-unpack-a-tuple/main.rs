// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.2 Unpacking a Tuple
// Prints exactly what unpack_a_tuple.py prints. The Takeaways claim is checked
// with an assertion, which prints nothing when it passes.

// Code 5.2.2
fn main() {
    let pair = ("Ana", 90);
    // one let, two variables
    let (name, score) = pair;
    println!("{name}: {score}");

    let scores = [("Ben", 72), ("Cy", 85)];
    // each element of the array is unpacked as the loop reaches it
    for (index, (name, score)) in scores.into_iter().enumerate() {
        println!("    row {index}: {name} scored {score}");
    }

    // Takeaway 4: pair is still usable, because its fields are Copy
    assert_eq!(pair, ("Ana", 90));
}
