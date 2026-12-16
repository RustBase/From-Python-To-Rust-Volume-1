// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 6.3 Handling Integer Overflow
// overflow.py prints the exact total and refuses the purchase, because a
// Python int has no limit. This program shows the four answers Rust can give
// for the same multiplication in a u32, so the two outputs differ on purpose.
// The Watch out claims are checked with assertions, which print nothing when
// they pass.

// Code 6.3.2
fn main() {
    let balance: u32 = 50_000;
    let price: u32 = 1_000_000;
    let quantity: u32 = 4_295;

    // the true total, 4,295,000,000, does not fit in a u32
    match price.checked_mul(quantity) {
        Some(total) => println!("checked: total: {total}"),
        None => println!("checked: order refused, total too large"),
    }

    // wraps around to 32,704, which is less than the balance
    let total = price.wrapping_mul(quantity);
    let verdict = if total <= balance { "approved" } else { "refused" };
    println!("wrapping: total: {total}, purchase: {verdict}");

    // stops at the largest u32
    let total = price.saturating_mul(quantity);
    let verdict = if total <= balance { "approved" } else { "refused" };
    println!("saturating: total: {total}, purchase: {verdict}");

    // the wrapped value, and whether it wrapped
    let (total, wrapped) = price.overflowing_mul(quantity);
    println!("overflowing: total: {total}, wrapped: {wrapped}");

    // Code 6.3.3: this division panics in every build; the panic is caught
    // here so that the program can go on, and its message is not printed
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let outcome = std::panic::catch_unwind(|| divide(i32::MIN, -1));
    std::panic::set_hook(hook);
    assert!(outcome.is_err());
    assert_eq!(i32::MIN.checked_div(-1), None);
    // Watch out: unsigned types overflow at zero too
    assert_eq!(3_u8.checked_sub(5), None);
    assert_eq!(3_u8.saturating_sub(5), 0);
    // Watch out: a wider type removes the question
    assert_eq!(u64::from(price) * u64::from(quantity), 4_295_000_000);
}

// Code 6.3.3
fn divide(dividend: i32, divisor: i32) -> i32 {
    dividend / divisor
}
