// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 9.5 Printing Without a Newline and to Standard Error
// Prints exactly what print_to_stderr.py prints, on stdout and on stderr. The Takeaway
// and Watch out claims are checked with assertions, which print nothing when they pass.

use std::io::Write;

// Code 9.5.4
fn readings() {
    let readings = ["12", "oops", "30"];
    let mut total = 0;

    for (index, reading) in readings.into_iter().enumerate() {
        match reading.parse::<i32>() {
            Ok(value) => {
                total += value;
                println!("    reading {index}: kept {value}");
            }
            Err(_) => eprintln!("    reading {index}: skipping {reading}"),
        }
    }

    println!("total: {total}");
}

fn main() {
    // Code 9.5.2
    let items = ["tea", "milk", "rice"];

    println!("order: {} items", items.len());
    // the separator goes before every item but the first
    let mut first = true;
    for item in items {
        if !first {
            print!(", ");
        }
        print!("{item}");
        first = false;
    }
    println!();
    print!("packing... ");
    println!("done");

    readings();

    // Takeaway: the separator of print(1, 2, 3, sep="-") goes into the format string
    assert_eq!(format!("{}-{}-{}", 1, 2, 3), "1-2-3");
    // Takeaway: join builds the same text as the loop
    assert_eq!(items.join(", "), "tea, milk, rice");

    // Watch out: flush returns a Result
    print!("");
    assert!(std::io::stdout().flush().is_ok());
}
