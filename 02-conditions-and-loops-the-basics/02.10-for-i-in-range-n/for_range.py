# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.10 Counting Loops

# Code 2.10.1
count = 3

for seat in range(count):
    print(f"    seat {seat}")

for lap in range(1, count + 1):
    print(f"    lap {lap} of {count}")

for _ in range(2):
    print("    hip hip hooray")
