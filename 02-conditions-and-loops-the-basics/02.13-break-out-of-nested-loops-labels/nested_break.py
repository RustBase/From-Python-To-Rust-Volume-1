# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.13 Breaking out of Nested Loops

# Code 2.13.1
# True means the seat is taken
seats = [
    [True, True, True],
    [True, False, True],
    [False, True, True],
]
checked = 0
found = False

for row in range(3):
    for seat in range(3):
        checked += 1
        if not seats[row][seat]:
            print(f"        row {row}, seat {seat}: free, break the inner loop")
            found = True
            break
        print(f"        row {row}, seat {seat}: taken")
    if found:
        print("    found: break the outer loop")
        break

print(f"checked {checked} seats")
