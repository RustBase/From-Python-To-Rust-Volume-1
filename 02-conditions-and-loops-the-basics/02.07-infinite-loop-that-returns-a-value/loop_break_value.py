# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.7 Infinite Loops That Return a Value

# Code 2.7.1
taken = [8080, 8081, 8083]
port = 8080
tries = 0

while True:
    tries += 1
    if port not in taken:
        print(f"    try {tries}: port {port} is free, break with it")
        free = port
        break
    print(f"    try {tries}: port {port} is taken")
    port += 1

print(f"first free port: {free} (after {tries} tries)")
