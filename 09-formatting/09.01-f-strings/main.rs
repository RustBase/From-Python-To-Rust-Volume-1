// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 9.1 String Interpolation
// Prints exactly what f_strings.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 9.1.2
fn main() {
    let name = "John";
    let items = 3;

    println!("Hello, {name}!");
    let line: String = format!("{name} bought {items} items");
    println!("{line}");
    println!("{{name}} is written in braces");

    values_after_the_string();

    // Takeaway: format! returns the same text that println! prints
    assert_eq!(line, "John bought 3 items");
    assert_eq!(format!("{{name}}"), "{name}");
    // Takeaway: a name in the braces and a value after the string agree
    assert_eq!(format!("{name} bought {items} items"),
               format!("{} bought {} items", name, items));
    // Takeaway: by position, a value can be used twice
    assert_eq!(format!("{0} {0}", name), "John John");
    // Takeaway: names and values after the string can be mixed
    assert_eq!(format!("{name} has {} letters", name.len()), "John has 4 letters");

    // Watch out: format! borrows, the String stays usable
    let owned = String::from("John");
    let greeting = format!("Hi {owned}");
    assert_eq!(owned, "John");
    assert_eq!(greeting, "Hi John");

    // Watch out: a whole float prints with no point under {}
    let whole = 7.0;
    assert_eq!(format!("{whole}"), "7");
    assert_eq!(format!("{whole:?}"), "7.0");
    assert_eq!(format!("{whole:.1}"), "7.0");

    // Watch out: f"{items=}" written by hand
    assert_eq!(format!("items={items:?}"), "items=3");

    // Watch out: % on numbers is the remainder, %s in a format string is text
    assert_eq!(7 % 3, 1);
    assert_eq!(format!("%s"), "%s");

    // Takeaway: len() counts bytes, which equals the characters for ASCII
    assert_eq!("John".len(), "John".chars().count());
}

// Code 9.1.4
fn values_after_the_string() {
    let first = "John";
    let last = "Smith";
    let count = 3;

    // by order
    println!("{} has {} items", first, count);
    // by position
    println!("{0} {1}, or {1}, {0}", first, last);
    // by name
    println!("{who} has {n} items", who = first, n = count);
    // an expression, after the string
    println!("{first} has {} letters", first.len());
}
