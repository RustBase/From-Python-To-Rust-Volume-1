// Copyright (c) 2026 ToRust
// SPDX-License-Identifier: MIT

// Recipe 2.7 Infinite Loops That Return a Value
// Prints exactly what loop_break_value.py prints.

// Code 2.7.2
fn main() {
    // the ports that are already in use
    let taken = [8080, 8081, 8083];
    let mut port = 8080;
    let mut tries = 0;

    // free gets the value that break carries out of the loop
    let free = loop {
        tries += 1;
        if !taken.contains(&port) {
            println!("    try {tries}: port {port} is free, break with it");
            break port;
        }
        println!("    try {tries}: port {port} is taken");
        port += 1;
    };

    println!("first free port: {free} (after {tries} tries)");
}
