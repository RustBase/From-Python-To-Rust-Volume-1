// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.4 Raw Strings
// Prints exactly what raw_strings.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.4.2
fn main() {
    // backslashes stay as typed
    let path = r"C:\Users\mary\notes.txt";
    // the same text with escapes
    let escaped = "C:\\Users\\mary\\notes.txt";
    // with # on both sides, the text may hold double quotes
    let log = r#"saved "notes.txt" to C:\backup"#;

    println!("path: {path}");
    println!("escaped: {escaped}");
    println!("log: {log}");

    // Takeaway: the raw and the escaped literal are the same &str
    assert_eq!(path, escaped);
    let _: &str = log;
    assert_eq!(log, "saved \"notes.txt\" to C:\\backup");
    // Takeaway: \n in a raw string is two characters
    assert_eq!(r"\n".len(), 2);
    assert_eq!("\n".len(), 1);
    // Watch out: a raw string may end with a backslash
    let folder = r"C:\temp\";
    assert_eq!(folder, "C:\\temp\\");
    // Watch out: "# inside the text needs two hashes
    let css = r##"a[href="#top"]"##;
    assert_eq!(css, "a[href=\"#top\"]");
    // Watch out: a raw string may span lines
    let two = r"a
b";
    assert_eq!(two, "a\nb");
    // Watch out: the raw byte string prefix is br
    assert_eq!(br"\d", b"\\d");
}
