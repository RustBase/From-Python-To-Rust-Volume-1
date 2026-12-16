// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.3 Declaring a Mutable Variable
// Prints exactly what change_later.py prints.

fn main() {
    // The mut keyword makes a variable mutable, so it can be changed later
    let mut score = 0;
    println!("The current score is {score}");
    score += 10;
    println!("Score is updated to {score}");
    score += 5;
    println!("Final score is {score}");
}
