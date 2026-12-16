# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.2 Chained Comparisons

# Code 7.2.1
for index, temp in enumerate([16, 18, 24, 25, 30, 31]):
    if 18 <= temp < 25:
        band = "comfortable"
    elif 25 <= temp <= 30:
        band = "warm"
    else:
        band = "out of range"
    print(f"    temp {index}: {temp}, {band}")
