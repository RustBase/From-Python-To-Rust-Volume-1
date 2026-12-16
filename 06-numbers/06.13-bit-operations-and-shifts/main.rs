// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.13 Bitwise Operations and Shifts
// Prints exactly what bit_operations.py prints. The Watch out claim is checked
// with an assertion, which prints nothing when it passes.

// Code 6.13.2
const READ: u8 = 0b100;
const WRITE: u8 = 0b010;
const EXEC: u8 = 0b001;

fn main() {
    let mut perms = READ | WRITE;
    println!("perms: {perms:#b}");
    let can_write = if perms & WRITE != 0 { "yes" } else { "no" };
    println!("write: {can_write}");

    // clear the write bit
    perms &= !WRITE;
    println!("clear: {perms:#b}");

    // flip the execute bit
    perms ^= EXEC;
    println!("toggle: {perms:#b}");

    println!("bits set: {}", perms.count_ones());
    println!("left shift: {}, right shift: {}", perms << 3, perms >> 1);

    // Watch out: ! flips the eight bits of a u8
    assert_eq!(!2_u8, 253);
    // Watch out: bits shifted off the end are gone, 8 places is an overflow
    assert_eq!(5_u8 << std::hint::black_box(6), 64);
    assert_eq!(5_u8.checked_shl(8), None);
    // what a release build gives for 5_u8 << 8
    assert_eq!(5_u8.wrapping_shl(8), 5);
}
