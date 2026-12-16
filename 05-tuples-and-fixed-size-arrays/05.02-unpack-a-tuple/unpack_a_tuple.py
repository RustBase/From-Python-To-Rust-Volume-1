# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.2 Unpacking a Tuple

# Code 5.2.1
pair = ("Ana", 90)
name, score = pair
print(f"{name}: {score}")

scores = [("Ben", 72), ("Cy", 85)]
for index, (name, score) in enumerate(scores):
    print(f"    row {index}: {name} scored {score}")
