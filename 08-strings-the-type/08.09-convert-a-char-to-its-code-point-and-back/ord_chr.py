# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.9 Characters and Code Points

# Code 8.9.1
name = "RUST"
# from characters to code points
for index, ch in enumerate(name):
    code = ord(ch)
    print(f"    char {index}: {ch} is {code}")

# from code points to a string
codes = [82, 85, 83, 84]
word = ""
for code in codes:
    word += chr(code)
print(f"from code points: {word}")
