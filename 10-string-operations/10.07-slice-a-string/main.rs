// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 10.7 Slicing a String
// Prints exactly what slice_string.py prints. The panic of Code 10.7.3 and
// the Takeaway and Watch out claims are checked with assertions, which print
// nothing when they pass.

use std::panic;

// Code 10.7.5, as two functions so that one program runs all the pairs
// the byte position where character number char_index begins
fn byte_pos(text: &str, char_index: usize) -> usize {
    let mut count = 0;
    for (pos, _) in text.char_indices() {
        if count == char_index {
            return pos;
        }
        count += 1;
    }
    // past the last character: the end of the text
    text.len()
}

fn by_characters() {
    let title = "東京から京都へ";

    let tokyo = &title[..byte_pos(title, 2)];
    let kyoto = &title[byte_pos(title, 4)..byte_pos(title, 6)];
    let rest = &title[byte_pos(title, 4)..byte_pos(title, 100)];

    println!("tokyo: {tokyo}");
    println!("kyoto: {kyoto}");
    println!("rest: {rest}");
}

// the message of a caught panic
fn panic_message(outcome: std::thread::Result<usize>) -> String {
    match outcome {
        Ok(_) => String::from("no panic"),
        Err(payload) => match payload.downcast_ref::<String>() {
            Some(text) => text.clone(),
            None => String::from("other panic"),
        },
    }
}

// Code 10.7.2
fn main() {
    let line = "2026-11-04 ERROR disk full";

    let date = &line[..10];
    let level = &line[11..16];
    let message = &line[17..];
    // no negative positions: count back from the length
    let last_four = &line[line.len() - 4..];

    println!("date: {date}");
    println!("level: {level}");
    println!("message: {message}");
    println!("last_four: {last_four}");

    by_characters();

    // Code 10.7.3: get gives None, and the slice panics. The panics are
    // caught here so that the program can go on, and their messages are
    // compared instead of printed.
    let name = "日本茶";
    assert_eq!(name.get(..1), None);
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let inside = panic_message(panic::catch_unwind(|| name[..1].len()));
    // Watch out: no clamping
    let past = panic::catch_unwind(|| line[0..100].len());
    let backwards = panic::catch_unwind(|| line[16..11].len());
    panic::set_hook(hook);
    assert_eq!(
        inside,
        "end byte index 1 is not a char boundary; it is inside '日' (bytes 0..3 of string)"
    );
    assert_eq!(
        panic_message(past),
        "end byte index 100 is out of bounds for string of length 26"
    );
    assert_eq!(panic_message(backwards), "byte range starts at 16 but ends at 11");
    assert_eq!(line.get(0..100), None);

    // Takeaway 3: on ASCII text, bytes and characters agree
    assert_eq!(line.len(), line.chars().count());
    // Takeaway 4: get gives Some for a range that fits
    assert_eq!(line.get(11..16), Some("ERROR"));
    // Takeaway 5: a position past the end gives the length
    assert_eq!(byte_pos("東京から京都へ", 100), "東京から京都へ".len());
    // Watch out: the same numbers, different text
    assert_eq!(&"日本 tea"[3..6], "本");
    // Watch out: saturating_sub for a short text
    let short = "ab";
    assert_eq!(&short[short.len().saturating_sub(4)..], "ab");
    // Watch out: the slice is a view into line
    assert_eq!(date.as_ptr(), line.as_ptr());
    // Watch out: a character is a code point
    let decomposed = "cafe\u{301}";
    assert_eq!(&decomposed[..byte_pos(decomposed, 4)], "cafe");
}
