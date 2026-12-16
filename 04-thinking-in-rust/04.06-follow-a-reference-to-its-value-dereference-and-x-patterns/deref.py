# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.6 Dereferencing a Reference

# Code 4.6.1
def add_bonus(total, bonus):
    # a new int is returned, and the caller assigns it back
    return total + bonus


total = 40
total = add_bonus(total, 5)
print(f"total: {total}")

score = 72
# no copy is made: ints cannot change, so a second name acts like one
copy = score
print(f"copy: {copy}")
