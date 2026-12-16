// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.5 Replacing and Splitting
// Prints exactly what replace.py prints. The Takeaway and Watch out claims
// are checked with assertions, which print nothing when they pass.

// Code 10.5.4, as a function so that one program runs both pairs
fn split() {
    let lines = ["retries=3", "name=a=b", "verbose"];
    for (index, line) in lines.into_iter().enumerate() {
        match line.split_once('=') {
            Some((key, value)) => {
                println!("    line {index}: {key} -> [{value}]");
            }
            None => println!("    line {index}: {line}, no value"),
        }
    }

    match "archive.tar.gz".rsplit_once('.') {
        Some((stem, extension)) => {
            println!("stem: {stem}, extension: {extension}");
        }
        None => println!("no extension"),
    }
}

// Code 10.5.2
fn main() {
    let line = "error: disk full; error: retry later";
    let stamp = "2024-01-15-report";

    let softer = line.replace("error", "warning");
    // the counted variant is a method of its own
    let date = stamp.replacen('-', "/", 2);

    println!("softer: {softer}");
    println!("date: {date}");
    println!("line: {line}");

    split();

    // Takeaway 1: the original text is unchanged
    assert_eq!(line, "error: disk full; error: retry later");
    // Takeaway 2: the thing to find may be a char or a string
    assert_eq!(stamp.replacen("-", "/", 2), date);
    // Takeaway 4: the first separator for split_once, the last for rsplit_once
    assert_eq!("name=a=b".split_once('='), Some(("name", "a=b")));
    assert_eq!("name=a=b".rsplit_once('='), Some(("name=a", "b")));
    // Takeaway 5: the parts are views into the original text
    match "name=a=b".split_once('=') {
        Some((key, _)) => assert_eq!(key.as_ptr(), "name=a=b".as_ptr()),
        None => unreachable!(),
    }
    // Watch out: a new String even when nothing matched
    let same = line.replace("zebra", "horse");
    assert_eq!(same, line);
    assert_ne!(same.as_ptr(), line.as_ptr());
    // Watch out: matches do not overlap
    assert_eq!("aaa".replace("aa", "b"), "ba");
    // Watch out: an empty value is not a missing one
    assert_eq!("empty=".split_once('='), Some(("empty", "")));
    assert_eq!("verbose".split_once('='), None);
    // Watch out: an empty separator is allowed
    assert_eq!("abc".split_once(""), Some(("", "abc")));
    // a count of 0 changes nothing
    assert_eq!(stamp.replacen('-', "/", 0), stamp);
}
