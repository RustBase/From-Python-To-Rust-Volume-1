// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.2 Numeric Literals
// Prints exactly what numeric_literals.py prints. The Takeaways and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 6.2.2
fn main() {
    let population = 1_000_000;
    let mask = 0xFF;
    let mode = 0o755;
    let flags = 0b1010;
    // an exponent makes a floating-point number, inferred as f64 type
    let distance = 1e6;
    let step = 2.5e-3;

    println!(
        "population: {population}, mask: {mask}, mode: {mode}, flags: {flags}"
    );
    println!("distance: {distance:?}, step: {step:?}");

    // Takeaway 3: {} and {:?} print a floating-point number differently
    assert_eq!(format!("{}", distance), "1000000");
    assert_eq!(format!("{:?}", distance), "1000000.0");
    // Takeaway 4: a type suffix on the literal
    let level = 10u8;
    let ratio = 0.5_f32;
    assert_eq!((size_of_val(&level), size_of_val(&ratio)), (1, 4));
    // a minus sign in front of a literal in another base
    assert_eq!((-0xFF, -0o17, -0b1010), (-255, -15, -10));
    // Watch out: a negative number in hexadecimal shows its stored bits
    assert_eq!(format!("{:#x}", -255_i32), "0xffffff01");
    // Watch out: a leading zero is still decimal
    assert_eq!(017, 17);
    // Watch out: f32 after a hex literal is read as more hex digits
    assert_eq!(0xFF_f32, 0xFFF32);
}
