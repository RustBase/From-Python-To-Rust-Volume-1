# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 1.7 Assigning and Swapping Multiple Variables

# Code 1.7.1
# two names in one statement
left, right = "Ana", "Ben"
print(f"left: {left}, right: {right}")

# swap the two values
left, right = right, left
print(f"left: {left}, right: {right}")
