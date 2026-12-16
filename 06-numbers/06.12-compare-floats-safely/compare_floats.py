# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.12 Comparing Floats Safely

# Code 6.12.1
import math

total = 0.1 + 0.2
print(f"sum: {total}")

exact = "equal" if total == 0.3 else "not equal"
print(f"exact check: {exact}")
close = "close" if math.isclose(total, 0.3) else "not close"
print(f"tolerance check: {close}")
