# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.12 Errors as Return Values

# Code 4.12.1
def add(first_text, second_text):
    # int() raises ValueError if the text is not a number
    return int(first_text) + int(second_text)


for index, (first_text, second_text) in enumerate([("3", "5"), ("3", "x")]):
    try:
        print(f"    pair {index}: total {add(first_text, second_text)}")
    except ValueError:
        print(f"    pair {index}: error, not a number")
