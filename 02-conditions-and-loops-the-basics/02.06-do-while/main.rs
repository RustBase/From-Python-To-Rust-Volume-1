// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.6 Loops That Run at Least Once
// Prints exactly what do_while.py prints. The claim about a plain while loop
// is checked with an assertion, which prints nothing when it passes.

// Code 2.6.2
fn main() {
    let mut num = 1;
    let mut step = 0;
    println!("start: {num}");

    loop {
        step += 1;
        if num % 2 == 0 {
            num = num / 2;
        } else {
            num = 3 * num + 1;
        }
        println!("    step {step}: {num}");
        // the test at the bottom: stop once num is back at 1
        if num == 1 {
            println!("    break: back at 1 after {step} steps");
            break;
        }
    }

    checks();
}

fn checks() {
    // a plain while tests first, so from 1 its body never runs
    let mut num = 1;
    let mut steps = 0;
    while num != 1 {
        num = if num % 2 == 0 { num / 2 } else { 3 * num + 1 };
        steps += 1;
    }
    assert_eq!(steps, 0);
}
