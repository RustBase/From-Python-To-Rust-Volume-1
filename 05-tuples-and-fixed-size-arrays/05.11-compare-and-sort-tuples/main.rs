// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.11 Comparing and Sorting Tuples
// Prints exactly what compare_and_sort_tuples.py prints. The Takeaways claim
// about putting the score first is checked with an assertion, which prints
// nothing when it passes.

// Code 5.11.2
fn main() {
    let mut results = [("Cy", 85), ("Ana", 90), ("Ana", 70), ("Ben", 85)];

    // sorts by name, and by score where two names are equal
    results.sort();

    for (index, (name, score)) in results.into_iter().enumerate() {
        println!("    rank {index}: {name}, {score}");
    }

    // Takeaway 4: with the score first, the same call sorts by score
    let mut by_score = [(85, "Cy"), (70, "Ana"), (85, "Ben")];
    by_score.sort();
    assert_eq!(by_score, [(70, "Ana"), (85, "Ben"), (85, "Cy")]);
}
