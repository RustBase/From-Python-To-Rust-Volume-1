// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.14 Parsing a Number from a String
// Prints exactly what parse_numbers.py prints. The Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 6.14.2
fn main() {
    for (index, text) in ["42", " 17 ", "abc"].into_iter().enumerate() {
        // remove the spaces, then parse into an i32
        match text.trim().parse::<i32>() {
            Ok(quantity) => println!("    text {index}: quantity {quantity}"),
            Err(_) => println!("    text {index}: not a number, {text}"),
        }
    }

    // a whole number written in base 16
    match i32::from_str_radix("ff", 16) {
        Ok(color) => println!("color: {color}"),
        Err(_) => println!("not a hexadecimal number"),
    }

    // Watch out: parse does not skip spaces
    assert!(" 17 ".parse::<i32>().is_err());
    // Watch out: the type decides what is accepted
    assert!("3.5".parse::<i32>().is_err());
    assert_eq!("3.5".parse::<f64>(), Ok(3.5));
    assert!("-1".parse::<u8>().is_err());
    assert!("300".parse::<u8>().is_err());
    assert!("1_000".parse::<i32>().is_err());
}
