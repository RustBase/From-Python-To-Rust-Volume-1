// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.8 Break and Continue
// Prints exactly what break_and_continue.py prints. The Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 2.8.2
fn main() {
    let lines = [
        "# settings",
        "load config",
        "",
        "start server",
        "END",
        "never read",
    ];

    for (index, line) in lines.into_iter().enumerate() {
        // skip blank lines and comment lines
        if line.is_empty() || line.starts_with('#') {
            println!("    line {index}: continue, blank or comment");
            continue;
        }
        // stop reading at END
        if line == "END" {
            println!("    line {index}: break, END reached");
            break;
        }
        println!("    line {index}: run {line}");
    }

    checks();
}

fn checks() {
    // Watch out: in a while loop, update the counter before continue
    let mut i = 0;
    let mut odd_sum = 0;
    while i < 6 {
        i += 1;
        if i % 2 == 0 {
            continue;
        }
        odd_sum += i;
    }
    assert_eq!(odd_sum, 9);

    // Watch out: break leaves only the innermost loop
    let grid = [[1, 2, 3], [4, 5, 6]];
    let mut visited_sum = 0;
    for row in grid {
        for cell in row {
            if cell % 3 == 2 {
                break;
            }
            visited_sum += cell;
        }
    }
    assert_eq!(visited_sum, 5);
}
