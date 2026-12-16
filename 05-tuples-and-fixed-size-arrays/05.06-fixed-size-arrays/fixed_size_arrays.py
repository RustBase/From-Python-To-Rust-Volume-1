# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.6 Fixed Size Arrays

# Code 5.6.1
steps = [4200, 8100, 6500, 9900, 7300, 12000, 3000]
print(f"days: {len(steps)}, first day: {steps[0]}")

# change one item in place
steps[6] = 3500
print(f"updated steps: {steps}")

# seven zeros
counts = [0] * 7
print(f"next week: {counts}")
