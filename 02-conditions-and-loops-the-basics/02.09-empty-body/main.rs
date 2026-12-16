// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.9 Empty Blocks
// Prints exactly what empty_body.py prints. The claims about an empty function
// and todo!() are checked without printing anything.

// Code 2.9.2
fn main() {
    let events = ["click", "hover", "key"];
    let mut handled = 0;

    for (index, event) in events.into_iter().enumerate() {
        if event == "hover" {
            // ignored on purpose
        } else if event == "click" {
            println!("    event {index}: click, open menu");
            handled += 1;
        } else {
            println!("    event {index}: key, type letter");
            handled += 1;
        }
    }

    println!("handled {handled} of {} events", events.len());

    checks(events.len());
}

// note 3: a complete function that does nothing
fn on_shutdown() {}

// Watch out: todo!() builds in a function that must return a number
fn unfinished() -> i32 {
    todo!()
}

fn checks(count: usize) {
    on_shutdown();
    // never true here, so the todo!() line is never reached
    if count > 10 {
        unfinished();
    }
}
