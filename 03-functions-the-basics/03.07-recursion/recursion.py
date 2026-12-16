# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.7 Recursion

# Code 3.7.1
def factorial(num):
    if num == 0:
        return 1
    return num * factorial(num - 1)


print(f"5! = {factorial(5)}")
print(f"20! = {factorial(20)}")
