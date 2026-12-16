// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.16 Exact Decimal Arithmetic
// Prints exactly what exact_decimals.py prints. The claim that a decimal can
// be built from text is checked with an assertion, which prints nothing when
// it passes.

// Code 6.16.2
use rust_decimal::Decimal;

fn main() {
    let float_equal = 0.1 + 0.2 == 0.3;
    let answer = if float_equal { "equal" } else { "not equal" };
    println!("float: {answer}");

    // 0.1, 0.2 and 0.3, each made from its digits and one decimal place
    let sum = Decimal::new(1, 1) + Decimal::new(2, 1);
    let decimal_equal = sum == Decimal::new(3, 1);
    let answer = if decimal_equal { "equal" } else { "not equal" };
    println!("decimal: {answer}");

    // 19.99: the digits 1999 with two decimal places
    let price = Decimal::new(1999, 2);
    let subtotal = price * Decimal::from(3);
    println!("subtotal: {subtotal}");

    // Watch out: a decimal can also be built from text
    assert_eq!("19.99".parse::<Decimal>(), Ok(price));
    // Takeaway 4: trailing zeros are kept
    assert_eq!(Decimal::new(1900, 2).to_string(), "19.00");
    // Watch out: past its range, checked_add returns None
    assert_eq!(Decimal::MAX.checked_add(Decimal::ONE), None);
}
