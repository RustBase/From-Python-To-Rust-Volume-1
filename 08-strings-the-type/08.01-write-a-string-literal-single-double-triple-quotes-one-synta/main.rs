// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.1 String Literals
// Prints exactly what string_literals.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.1.2
fn main() {
    let greeting = "Hello";
    // an apostrophe needs no escape
    let shop = "Mary's café";
    // a double quote inside is escaped
    let quote = "She said \"hi\"";
    let title = "Menu";
    // the usual escapes, and a Unicode escape in braces
    let row = "tea\t2.50";
    let name = "caf\u{e9}";
    // single quotes hold one character, a char
    let initial = 'M';

    println!("greeting: {greeting}");
    println!("shop: {shop}");
    println!("quote: {quote}");
    println!("title: {title}");
    println!("row: {row}");
    println!("name: {name}");
    println!("initial: {initial}");

    // Takeaway: every literal in double quotes is a &str
    let _: &str = greeting;
    let _: char = initial;
    // Takeaway: the escape is the same text as the typed character
    assert_eq!(name, "café");
    assert_eq!("\u{e9}", "\u{00e9}");
    assert_eq!(row.len(), 8);
    // Takeaway: a char is not a one-letter &str
    assert_eq!(initial.to_string(), "M");
    // Watch out: \' is allowed but not needed
    assert_eq!("Mary\'s café", shop);
    // Watch out: concat! joins literals
    assert_eq!(concat!("Mary's ", "café"), shop);
    // Watch out: a Unicode escape takes one to six hex digits
    assert_eq!("\u{65e5}\u{672c}", "日本");
    assert_eq!("\u{20bb7}", "𠮷");
    // Syntax line 3: the escape works in a char literal too
    assert_eq!('\u{e9}', 'é');
    assert_eq!("\\", r"\");
}
