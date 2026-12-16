# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.4 Converting Between Numeric Types

# Code 6.4.1
temperature = 21.7
whole = int(temperature)
print(f"temperature: {temperature} -> {whole}")

count = 7
as_float = float(count)
print(f"count: {count} -> {as_float}")

for index, level in enumerate([200, 300]):
    if 0 <= level <= 255:
        print(f"    level {index}: {level} -> byte {level}")
    else:
        print(f"    level {index}: {level} -> out of range")
