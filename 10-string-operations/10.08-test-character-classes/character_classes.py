# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.8 Classifying Characters

# Code 10.8.1
for index, ch in enumerate("Ab7 日７-"):
    if ch.isupper():
        kind = "upper-case letter"
    elif ch.isalpha():
        kind = "letter"
    elif ch.isdigit():
        kind = "digit"
    elif ch.isspace():
        kind = "white space"
    else:
        kind = "other"
    print(f"    char {index}: [{ch}] {kind}")

# Code 10.8.3
for index, code in enumerate(["94016", "9401b", "94 16"]):
    if code.isdigit():
        print(f"    code {index}: {code}, digits only")
    else:
        print(f"    code {index}: {code}, not digits only")

# Code 10.8.5
for index, text in enumerate(["42", "-7", "3.5", "abc"]):
    try:
        int(text)
        kind = "whole number"
    except ValueError:
        kind = "not a whole number"
    print(f"    text {index}: {text}, {kind}")
