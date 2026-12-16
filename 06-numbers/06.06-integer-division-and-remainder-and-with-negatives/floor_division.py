# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.6 Integer Division and Remainder

# Code 6.6.1
import math

# what Rust's operators give, imitated in Python
print(f"toward zero: quotient {int(-7 / 2)}, remainder {int(math.fmod(-7, 2))}")
# what Python's operators give
print(f"rounded down: quotient {-7 // 2}, remainder {-7 % 2}")

utc_hour = 2
shift = -5
local_hour = (utc_hour + shift) % 24
day_shift = (utc_hour + shift) // 24
print(f"local hour: {local_hour}, day shift: {day_shift}")

# Code 6.6.3
total_seconds = 3725

minutes, seconds = divmod(total_seconds, 60)
print(f"{total_seconds} s = {minutes} min {seconds} s")
