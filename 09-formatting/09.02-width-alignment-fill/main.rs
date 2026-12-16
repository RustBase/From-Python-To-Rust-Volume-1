// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 9.2 Padding and Alignment
// Prints exactly what width_alignment_fill.py prints. The Takeaway and Watch
// out claims are checked with assertions, which print nothing when they pass.

// Code 9.2.2
fn main() {
    let title = "stock";
    let name = "kiwi";
    let qty = 12;

    // right, left and center in 10 characters
    println!("[{title:>10}]");
    println!("[{title:<10}]");
    println!("[{title:^10}]");
    // no alignment: text goes left, numbers go right
    println!("[{name:6}|{qty:6}]");

    fill_and_width_from_a_variable();
    zero_padding();

    // Takeaway: a width is a minimum, longer text is not cut
    assert_eq!(format!("{:>3}", "kiwifruit"), "kiwifruit");
    assert_eq!(format!("{:>6.3}", "kiwifruit"), "   kiw");
    // Takeaway: the width by position or by name
    assert_eq!(format!("{:>1$}", "kiwi", 6), "  kiwi");
    assert_eq!(format!("{:>w$}", "kiwi", w = 6), "  kiwi");
    // Takeaway: ljust, rjust and center as format strings
    assert_eq!(format!("{:<6}", "tea"), "tea   ");
    assert_eq!(format!("{:>6}", "tea"), "   tea");
    assert_eq!(format!("{:=^10}", "Menu"), "===Menu===");
    assert_eq!(format!("{:.<8}", "tea"), "tea.....");
    // Takeaway: the 0 flag puts the zeros after the sign
    assert_eq!(format!("{:05}", -42), "-0042");
    assert_eq!(format!("{:08.3}", -3.14159), "-003.142");
    assert_eq!(format!("{:#06x}", 255), "0x00ff");
    assert_eq!(zfill("42", 5), "00042");
    assert_eq!(zfill("+42", 5), "+0042");
    assert_eq!(zfill("12345", 3), "12345");

    // Watch out: a fill held in a variable, built by hand
    let fill = '*';
    let missing = 10_usize.saturating_sub(name.chars().count());
    let padded = format!("{}{name}", fill.to_string().repeat(missing));
    assert_eq!(padded, "******kiwi");
    // Watch out: a one-letter name in the fill position is the letter itself
    let f = '*';
    assert_eq!(format!("{name:f>6}"), "ffkiwi");
    assert_eq!(f, '*');

    // Watch out: the defaults, and a bool is text
    assert_eq!(format!("{:5}", 42), "   42");
    assert_eq!(format!("{:5}", 1.5), "  1.5");
    assert_eq!(format!("{:5}", "ab"), "ab   ");
    assert_eq!(format!("{:5}", 'c'), "c    ");
    assert_eq!(format!("{:6}", true), "true  ");
    assert_eq!(format!("{:05}", true), "true ");

    // Watch out: the 0 flag on text pads with spaces
    assert_eq!(format!("{:05}", "42"), "42   ");
    assert_eq!(format!("{:0>5}", "42"), "00042");

    // Watch out: a 0 fill does not know the sign, the 0 flag does
    assert_eq!(format!("{:0>5}", "-42"), "00-42");
    assert_eq!(format!("{:0>5}", -42), "00-42");

    // Watch out: an uneven gap goes to the right
    assert_eq!(format!("{:^5}", "ab"), " ab  ");
    assert_eq!(center("ab", 5), "  ab ");
    assert_eq!(center("abc", 6), " abc  ");
    assert_eq!(format!("{:^6}", "abc"), " abc  ");

    // Watch out: width counts characters, not bytes
    let cafe = format!("{:>5}", "caf\u{e9}");
    assert_eq!(cafe, " caf\u{e9}");
    assert_eq!(cafe.len(), 6);
    assert_eq!(format!("{:>4}", "\u{65e5}\u{672c}"), "  \u{65e5}\u{672c}");
    assert_eq!("caf\u{e9}".len(), 5);
    assert_eq!("caf\u{e9}".chars().count(), 4);
}

// Code 9.2.4
fn fill_and_width_from_a_variable() {
    let stock = [("apple", 3), ("kiwi", 12), ("blackcurrant", 150)];

    let mut width = 0;
    for (name, _) in stock {
        width = width.max(name.chars().count());
    }

    println!("{:*^w$}", " stock ", w = width + 6);
    for (name, qty) in stock {
        println!("{name:<width$} {qty:>5}");
    }
    println!("{:-<w$}", "", w = width + 6);
}

// Code 9.2.6
fn zfill(text: &str, width: usize) -> String {
    if text.starts_with('-') || text.starts_with('+') {
        let inner = width.saturating_sub(1);
        format!("{}{:0>inner$}", &text[..1], &text[1..])
    } else {
        format!("{text:0>width$}")
    }
}

fn zero_padding() {
    let frame = 7;
    let hours = 9;
    let minutes = 5;
    let balance = -42;
    let offset = "-42";

    println!("frame_{frame:04}.png");
    println!("time: {hours:02}:{minutes:02}");
    println!("balance: {balance:05}");
    println!("offset: {}", zfill(offset, 5));
}

// Python's str.center, for the Watch out on an uneven gap
fn center(text: &str, width: usize) -> String {
    let pad = width.saturating_sub(text.chars().count());
    let left = pad / 2 + (pad & width & 1);
    format!("{}{text}{}", " ".repeat(left), " ".repeat(pad - left))
}
