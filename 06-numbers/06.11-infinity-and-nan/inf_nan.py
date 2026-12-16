# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.11 Infinity and NaN

# Code 6.11.1
import math

readings = [21.5, math.nan, 22.0, 19.75, math.nan]

lowest = math.inf
print(f"lowest so far: {lowest}")

for index, reading in enumerate(readings):
    if math.isnan(reading):
        print(f"    reading {index}: NaN, skipped")
        continue
    print(f"    reading {index}: valid, {reading}")
    if reading < lowest:
        lowest = reading

print(f"lowest: {lowest}")
