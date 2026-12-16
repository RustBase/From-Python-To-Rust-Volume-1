// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.1 Choosing an Integer Type
// Prints exactly what integer_types.py prints. The claims about sizes are
// checked with assertions, which print nothing when they pass.

// Code 6.1.2
fn main() {
    // one color channel is a byte
    let red: u8 = 200;
    // five billion does not fit in 32 bits
    let file_size: u64 = 5_000_000_000;
    // can be negative
    let offset: i32 = -40;
    // a position in an array
    let index: usize = 2;

    println!(
        "red: {red}, file_size: {file_size}, offset: {offset}, index: {index}"
    );
    println!("u8 holds {} to {}", u8::MIN, u8::MAX);
    println!("i32 holds {} to {}", i32::MIN, i32::MAX);
    println!("u64 holds {} to {}", u64::MIN, u64::MAX);

    // with no type written, the compiler infers i32
    let count = 7;
    assert_eq!(size_of_val(&count), size_of::<i32>());
    // Takeaway 5: MAX and MIN belong to every numeric type
    assert_eq!(i32::MAX, 2_147_483_647);
    assert_eq!((u8::MIN, i8::MIN), (0, -128));
    assert!(f64::MAX > 1.0e300 && f64::MIN < -1.0e300);
    // Takeaway 3: unsigned reaches twice as high
    assert_eq!((u8::MAX, i8::MAX), (255, 127));
    // the sizes in the table, in bytes
    assert_eq!((size_of::<i8>(), size_of::<i16>(), size_of::<i64>(), size_of::<u128>()), (1, 2, 8, 16));
    assert_eq!(size_of::<isize>(), size_of::<usize>());
    // Takeaway 2: underscores can go between any two digits
    assert_eq!(10_0_0, 1000);
    // the opening: an age fits in a u8, which takes one byte
    let age: u8 = 36;
    assert_eq!(size_of_val(&age), 1);
}
