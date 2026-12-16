# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.14 Parsing a Number from a String

# Code 6.14.1
for index, text in enumerate(["42", " 17 ", "abc"]):
    try:
        quantity = int(text)
        print(f"    text {index}: quantity {quantity}")
    except ValueError:
        print(f"    text {index}: not a number, {text}")

color = int("ff", 16)
print(f"color: {color}")
