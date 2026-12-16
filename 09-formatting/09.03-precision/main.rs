// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 9.3 Formatting Numbers
// Prints exactly what precision.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 9.3.4
fn bases() {
    let register = 173;

    println!("hex: {register:x} {register:X} {register:#x}");
    println!("octal: {register:o} {register:#o}");
    println!("binary: {register:b} {register:#b}");
}

// Code 9.3.6
fn scientific() {
    let capacitance = 4.7e-11;
    let charge = 1.602e-19;

    println!("capacitance: {capacitance:.2e}");
    println!("charge: {charge:.3e}");
    println!("charge: {charge:.3E}");
}

fn main() {
    // Code 9.3.2
    let temperature = 21.456;
    let change = 1.2;
    let low = -0.75;
    let places = 1;

    println!("temperature: {temperature:.2}");
    println!("whole: {temperature:.0}");
    println!("setting: {temperature:.places$}");
    println!("change: {change:+.2}");
    println!("low: {low:+.2}");

    bases();
    scientific();

    // Takeaway: the same digits as Python, ties included
    assert_eq!(format!("{:.2}", 0.125), "0.12");
    assert_eq!(format!("{:.2}", 2.675), "2.67");
    // Takeaway: {:#x} is hex(), {:#o} is oct(), {:#b} is bin()
    assert_eq!(format!("{:#x} {:#o} {:#b}", 173, 173, 173), "0xad 0o255 0b10101101");

    // Watch out: .2 counts decimal places, not significant digits
    assert_eq!(format!("{:.2}", 3.14159), "3.14");
    assert_eq!(format!("{:.2}", 1234.5), "1234.50");

    // Watch out: precision on an integer does nothing
    assert_eq!(format!("{:.2}", 42), "42");
    assert_eq!(format!("{:.2}", 42 as f64), "42.00");

    // Watch out: a negative number shows the bits of its own type
    assert_eq!(format!("{:x}", -1_i8), "ff");
    assert_eq!(format!("{:x}", -1), "ffffffff");
    assert_eq!(format!("{:#x}", -255), "0xffffff01");
    assert_eq!(format!("-{:#x}", (-255_i32).unsigned_abs()), "-0xff");

    // Watch out: the uppercase prefix stays lowercase
    assert_eq!(format!("{:#X}", 173), "0xAD");

    // Watch out: no + and no padding in the exponent
    assert_eq!(format!("{:.2e}", 1500000.0), "1.50e6");
    assert_eq!(format!("{:.2e}", 0.00125), "1.25e-3");

    // Watch out: with no precision, {:e} writes the shortest form
    assert_eq!(format!("{:e}", 1500000.0), "1.5e6");
    assert_eq!(format!("{:.6e}", 1500000.0), "1.500000e6");
}
