// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 3.8 Lambdas and Closures
// Prints exactly what lambdas_and_closures.py prints. The claims from the
// Takeaways and Watch out are checked with assertions, which print nothing
// when they pass.

// Code 3.8.2
fn main() {
    // a closure with one parameter
    let double = |num: i32| num * 2;
    println!("double(21) = {}", double(21));

    let limit = 100;
    // the closure uses limit from the code around it
    let is_over = |price: i32| price > limit;

    for (index, price) in [120, 45, 300, 80].into_iter().enumerate() {
        if is_over(price) {
            println!("    price {index}: {price} is over the limit");
        }
    }

    checks();
}

fn checks() {
    // Takeaway 4: a closure with a block as its body
    let with_tax = |price: i32| {
        let tax = price / 10;
        price + tax
    };
    assert_eq!(with_tax(120), 132);

    // Watch out: the parameter type is settled by the first use
    let triple = |num| num * 3;
    assert_eq!(triple(5), 15);

    // Watch out: a closure that changes a captured variable needs mut twice
    let mut count = 0;
    let mut bump = || count += 1;
    bump();
    bump();
    assert_eq!(count, 2);
}
