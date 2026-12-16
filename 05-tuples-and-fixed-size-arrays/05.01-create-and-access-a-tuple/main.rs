// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 5.1 Creating and Accessing a Tuple
// Prints exactly what create_and_access_a_tuple.py prints. The Watch out claim
// is checked with assertions, which print nothing when they pass.

// Code 5.1.2
fn main() {
    // a tuple of three types, inferred as (&str, i32, f64)
    let record = ("Mary", 36, 1.65);
    let point = (3, 4);

    println!("name: {}", record.0);
    println!("age: {}", record.1);
    println!("height: {}", record.2);
    println!("point: {:?}", point);

    // Watch out: a tuple declared with let mut can be changed field by field
    let mut changed = record;
    changed.1 = 37;
    assert_eq!(changed.1, 37);
    assert_eq!(record.1, 36);

    // Watch out: twelve fields can still be compared and printed
    let twelve = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    assert_eq!(twelve, (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12));
    assert_eq!(format!("{:?}", twelve), "(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)");
    // thirteen fields can be created, copied, unpacked and read, but not
    // printed with {:?} or compared
    let thirteen = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13);
    assert_eq!(thirteen.12, 13);
    let copy = thirteen;
    let (first, .., last) = thirteen;
    assert_eq!((first, last, copy.12), (1, 13, 13));
}
