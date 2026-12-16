// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.15 Arbitrary Precision Integers
// Prints exactly what big_integers.py prints. The claim that 35! does not fit
// even the largest built-in type is checked with assertions,
// which print nothing when they pass.

// Code 6.15.2
use num_bigint::BigInt;

fn main() {
    // start from 1 and multiply by 1, 2, 3, up to 35
    let mut fact35 = BigInt::from(1);
    for factor in 1..=35 {
        fact35 *= factor;
    }
    println!("35! = {fact35}");

    let two_200 = BigInt::from(2).pow(200);
    println!("2**200 = {two_200}");

    // 35! has 41 digits; a u128 ends at 39 digits
    assert_eq!(fact35.to_string().len(), 41);
    assert_eq!(u64::MAX.to_string().len(), 20);
    assert_eq!(u128::MAX.to_string().len(), 39);
}
