// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.3 Trimming Whitespace
// Prints exactly what strip_whitespace.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

// Code 10.3.4
fn trim_characters() {
    let banner = "==[ Disk full ]==";
    let code = "000123";
    let price = "3.1400";

    // an array of char is a set of characters
    println!("banner: {}", banner.trim_matches(['=', '[', ']', ' ']));
    println!("code: {}", code.trim_start_matches('0'));
    println!("price: {}", price.trim_end_matches('0'));
}

// Code 10.3.6
fn strip_prefix_suffix() {
    let files = ["test_login.py", "conftest.py"];

    for (index, name) in files.into_iter().enumerate() {
        match name.strip_prefix("test_") {
            Some(rest) => println!("    file {index}: test, {rest}"),
            None => println!("    file {index}: not a test, {name}"),
        }
        // like removesuffix: the name itself when .py is missing
        let stem = name.strip_suffix(".py").unwrap_or(name);
        println!("    file {index}: stem {stem}");
    }
}

// Code 10.3.2
fn main() {
    let name = "   John Smith  ";
    let line = "John Smith\r\n";

    println!("both ends: [{}]", name.trim());
    println!("start: [{}]", name.trim_start());
    println!("end: [{}]", name.trim_end());
    println!("line end: [{}]", line.trim_end());

    trim_characters();
    strip_prefix_suffix();

    // Takeaway: the result is a view into the original, nothing copied
    let trimmed = name.trim();
    assert_eq!(trimmed.as_ptr(), name[3..].as_ptr());
    // Watch out: to keep the text, make a String of it
    let kept: String;
    {
        let raw = String::from("  John Smith  ");
        kept = raw.trim().to_string();
    }
    assert_eq!(kept, "John Smith");

    // Takeaway: trim_end takes \r\n too
    assert_eq!("John \r\n".trim_end(), "John");
    assert_eq!("John \r\n".trim_end_matches(['\r', '\n']), "John ");

    // Watch out: a &str pattern is a sequence, not a set
    assert_eq!("abbac".trim_start_matches("ab"), "bac");
    assert_eq!("ababc".trim_start_matches("ab"), "c");
    assert_eq!("abbac".trim_start_matches(['a', 'b']), "c");

    // Watch out: whitespace goes only if it is in the set
    assert_eq!(" --x-- ".trim_matches('-'), " --x-- ");
    assert_eq!(" --x-- ".trim().trim_matches('-'), "x");

    // Watch out: the ends can vanish entirely
    assert_eq!("000".trim_start_matches('0'), "");

    // Watch out: strip_prefix removes one copy, trim_start_matches all
    assert_eq!("test_test_a".strip_prefix("test_"), Some("test_a"));
    assert_eq!("test_test_a".trim_start_matches("test_"), "a");

    // Takeaway: None when the prefix is missing
    assert_eq!("conftest.py".strip_prefix("test_"), None);
    assert_eq!("conftest.py".strip_prefix("test_").unwrap_or("conftest.py"), "conftest.py");
    assert_eq!("test_a".strip_prefix("TEST_"), None);
}
