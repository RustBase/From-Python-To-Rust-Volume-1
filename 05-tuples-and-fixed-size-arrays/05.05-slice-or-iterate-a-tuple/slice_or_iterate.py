# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.5 Slicing and Iterating a Tuple

# Code 5.5.1
point = (10, 20, 30)

for index, value in enumerate(point):
    print(f"    reading {index}: {value}")

print(f"after the first: {point[1:]}")
print(f"count: {len(point)}")
found = "found" if 20 in point else "missing"
print(f"search for 20: {found}")
