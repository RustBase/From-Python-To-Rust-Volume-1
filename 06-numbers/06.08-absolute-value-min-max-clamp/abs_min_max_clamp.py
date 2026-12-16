# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.8 Clamping a Number to a Range

# Code 6.8.1
# the two markers may arrive in reverse order
start = 10
finish = 3

distance = abs(start - finish)
lower = min(start, finish)
higher = max(start, finish)
print(f"distance: {distance}")
print(f"range: {lower} to {higher}")

volume = 10
change = -15
# keep the result between 0 and 100
new_volume = max(0, min(volume + change, 100))
print(f"new volume: {new_volume}")
