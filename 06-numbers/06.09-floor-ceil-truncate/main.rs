// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.9 Directed Rounding
// Prints exactly what floor_ceil_trunc.py prints. The Takeaways and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 6.9.2
fn main() {
    // loyalty points: one point for every full dollar spent (round down)
    let order_total: f64 = 89.95;
    let points = order_total.floor() as u32;

    // carrier billing: every started kilogram is charged (round up)
    let package_kg: f64 = 3.1;
    let billable_kg = package_kg.ceil() as u32;

    // price drop in whole dollars, without overstating it (toward zero)
    let price_change: f64 = -14.75;
    let whole_dollars = price_change.trunc() as i32;

    // packing: 23 items, at most 10 to a box (integer division, rounded up)
    let items: u32 = 23;
    let per_box: u32 = 10;
    let boxes = items.div_ceil(per_box);

    println!("points earned: {points}");
    println!("billable weight: {billable_kg} kg");
    println!("price change: {whole_dollars} dollars");
    println!("boxes needed: {boxes}");

    // Takeaway 3: floor would overstate the price drop
    assert_eq!(price_change.floor() as i32, -15);
    // Watch out: as alone already truncates
    assert_eq!(price_change as i32, -14);
}
