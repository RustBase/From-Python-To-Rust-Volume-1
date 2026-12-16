# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.3 Blocks as Expressions

# Code 4.3.1
def shipping(weight):
    if weight <= 1:
        return 5
    elif weight <= 5:
        return 8
    else:
        return 12


first = shipping(1)
second = shipping(3)
total = first + second + shipping(9)
print(f"total fees: {total}")
