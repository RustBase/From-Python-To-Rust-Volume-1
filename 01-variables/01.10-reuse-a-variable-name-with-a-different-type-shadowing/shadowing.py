# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 1.10 Shadowing a Variable Name

# Code 1.10.1
# text from the form
field = "Lisbon"
print(f"field holds the text: {field}")

# the same name, now an int
field = len(field)
print(f"field now holds its length: {field}")

# the same name, a new int
field = 20 - field
print(f"field now holds the room left: {field}")
