// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 8.5 Multiline Strings
// Prints exactly what multi_line.py prints. The Takeaway and Watch out
// claims are checked with assertions, which print nothing when they pass.

// Code 8.5.2
fn main() {
    // the backslash after the quote drops the first newline
    let help_text = "\
Usage: tidy [options]
  -s  sort lines
  -u  remove duplicates";

    // a backslash at the end of a line joins it to the next
    let note = "A long sentence written on two source lines \
                still prints as one line.";

    println!("{help_text}");
    println!("{note}");

    // Takeaway 1: every newline and space inside the quotes is kept
    assert_eq!(
        help_text,
        "Usage: tidy [options]\n  -s  sort lines\n  -u  remove duplicates"
    );
    // Takeaway 3: one line, with the one space before the backslash
    assert_eq!(
        note,
        "A long sentence written on two source lines still prints as one line."
    );
    // Watch out: without the opening backslash, the text starts with a newline
    let leading = "
Usage";
    assert_eq!(leading, "\nUsage");
    // Watch out: indentation inside the literal is part of the string
    let indented = "Usage:
        -s";
    assert_eq!(indented, "Usage:\n        -s");
    // Watch out: concat! keeps the indentation of the code out of the text
    let joined = concat!(
        "Usage: tidy [options]\n",
        "  -s  sort lines\n",
        "  -u  remove duplicates",
    );
    assert_eq!(joined, help_text);
    // Watch out: the end-of-line backslash also drops the next line's spaces
    let eaten = "a\
                 b";
    assert_eq!(eaten, "ab");
    let kept = "a \
                b";
    assert_eq!(kept, "a b");
    let xy = "x\
    y";
    assert_eq!(xy, "xy");
}
