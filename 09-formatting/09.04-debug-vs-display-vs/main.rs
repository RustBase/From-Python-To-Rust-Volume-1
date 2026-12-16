// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 9.4 Debug and Display Output
// Prints exactly what debug_vs_display.py prints. The Takeaway and Watch out claims are
// checked with assertions, which print nothing when they pass.

fn main() {
    // Code 9.4.2
    let shop = "Mary's Bakery\n";
    let scores = [72, 85];
    let point = (3, 4);
    let nickname: Option<&str> = None;

    println!("display: {shop}");
    println!("debug: {shop:?}");
    println!("scores: {scores:?}");
    println!("point: {point:?}");
    println!("nickname: {nickname:?}");

    // Takeaway: the two forms as a String
    assert_eq!(shop.to_string(), "Mary's Bakery\n");
    assert_eq!(format!("{shop:?}"), r#""Mary's Bakery\n""#);
    // Takeaway: {:#?} writes one item per line
    assert_eq!(format!("{point:#?}"), "(\n    3,\n    4,\n)");

    // Watch out: double quotes, with inner double quotes escaped
    assert_eq!(format!("{:?}", "say \"hi\""), r#""say \"hi\"""#);
    assert_eq!(format!("{:?}", ["red", "blue"]), "[\"red\", \"blue\"]");
    assert_eq!(format!("{:?}", 'x'), "'x'");
    assert_eq!(format!("{:?}", "\0"), r#""\0""#);
    assert_eq!(format!("{:?}", "\u{7f}"), r#""\u{7f}""#);

    // Watch out: Some shows that the value is wrapped
    assert_eq!(format!("{:?}", Some(3)), "Some(3)");

    // Watch out: floats under {} and {:?}
    assert_eq!(format!("{}", 7.0), "7");
    assert_eq!(format!("{:?}", 7.0), "7.0");
    assert_eq!(format!("{}", 1e16), "10000000000000000");
    assert_eq!(format!("{:?}", 1e16), "1e16");
}
