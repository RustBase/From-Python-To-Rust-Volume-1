# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.9 Returning a Tuple from a Function

# Code 5.9.1
def low_high(first, second):
    if first <= second:
        return first, second
    return second, first


low, high = low_high(85, 72)
print(f"low: {low}, high: {high}")
