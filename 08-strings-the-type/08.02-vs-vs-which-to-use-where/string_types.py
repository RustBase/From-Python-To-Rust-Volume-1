# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.2 Owned Strings and String Slices

# Code 8.2.1
def greet(name: str) -> str:
    return f"Hello, {name}"

# a literal
name = "John"
# text built while the program runs, then extended
full = f"{name} Smith"
full += ", PhD"

print(greet(name))
print(greet(full))
