// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 1.5 Declaring a Constant
// Prints exactly what constant.py prints.

// Code 1.5.2
// declare PI as a constant of f64 type
const PI: f64 = 3.14159;
// declare MAX_SPEED_KMH as a constant of u8 type
const MAX_SPEED_KMH: u8 = 25;

fn main() {
    // declare radius, inferred as f64 type
    let radius = 0.5;
    // declare circumference, inferred as f64 type
    let circumference = 2.0 * PI * radius;

    println!("wheel circumference: {circumference} m");
    println!("speed limit: {MAX_SPEED_KMH} km/h");
}
