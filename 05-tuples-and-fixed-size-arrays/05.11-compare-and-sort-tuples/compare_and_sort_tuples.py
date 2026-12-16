# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.11 Comparing and Sorting Tuples

# Code 5.11.1
results = [("Cy", 85), ("Ana", 90), ("Ana", 70), ("Ben", 85)]

# sorts by name, and by score where two names are equal
results.sort()

for index, (name, score) in enumerate(results):
    print(f"    rank {index}: {name}, {score}")
