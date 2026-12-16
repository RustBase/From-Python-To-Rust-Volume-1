// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 4.9 Dropping a Variable
// Prints exactly what delete_variable.py prints. The claim about a block is
// checked with an assertion, which prints nothing when it passes.

// Code 4.9.2
fn main() {
    let report = String::from("quarterly numbers");
    let size = report.len();

    // the text is freed here, and report cannot be used afterward
    drop(report);

    println!("size: {size}");

    // Takeaway 4: a block ends the value at its closing brace
    let block_size = {
        let report = String::from("quarterly numbers");
        report.len()
    };
    assert_eq!(block_size, size);
}
