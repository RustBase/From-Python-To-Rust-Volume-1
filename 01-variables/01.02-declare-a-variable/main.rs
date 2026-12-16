// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.2 Declaring a Variable
// Prints exactly what declare_variable.py prints. The other ways and the Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 1.2.2
fn main() {
    // declare city, inferred as &str type
    let city = "Lisbon";
    // declare temperature, inferred as f64 type
    let temperature = 21.5;
    // declare readings, inferred as i32 type
    let readings = 4;
    // declare humidity as u8 type ( explicit )
    let humidity: u8 = 63;

    println!("{city}: {temperature} C \
    from {readings} readings, humidity {humidity}%");
}
