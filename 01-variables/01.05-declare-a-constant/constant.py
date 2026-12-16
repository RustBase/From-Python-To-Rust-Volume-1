# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 1.5 Declaring a Constant

# Code 1.5.1
from typing import Final

# a constant by convention
PI = 3.14159
# a constant that a type checker will guard
MAX_SPEED_KMH: Final = 25

radius = 0.5
circumference = 2 * PI * radius

print(f"wheel circumference: {circumference} m")
print(f"speed limit: {MAX_SPEED_KMH} km/h")
