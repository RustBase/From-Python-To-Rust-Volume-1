# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.8 Copy Types and Move Types

# Code 4.8.1
original = 5
copy = original
copy += 1
print(f"original = {original}, copy = {copy}")

label = "origin"
tag = label
print(f"label = {label}, tag = {tag}")
