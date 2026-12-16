// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.1 Boolean Literals and Operators
// Prints what bool_ops.py prints, except that a bool prints as true or false
// where Python prints True or False. The claim about stopping early is checked
// with assertions, which print nothing when they pass.

// Code 2.1.2
fn main() {
    // declare three flags, each inferred as bool type
    let is_admin = false;
    let is_owner = true;
    let is_locked = false;

    // || for or, && for and, ! for not
    let can_edit = (is_admin || is_owner) && !is_locked;
    let can_delete = is_admin && !is_locked;

    println!("can edit: {can_edit}");
    println!("can delete: {can_delete}");

    checks();
}

// counts how often it was called
fn check(calls: &mut u32, v: bool) -> bool {
    *calls += 1;
    v
}

fn checks() {
    // && and || stop early
    let mut calls = 0;
    let _ = check(&mut calls, false) && check(&mut calls, true);
    assert_eq!(calls, 1);
    let _ = check(&mut calls, true) || check(&mut calls, false);
    assert_eq!(calls, 2);

    // without parentheses: ! first, then &&, then ||
    assert_eq!(true || false && !true, true);
}
