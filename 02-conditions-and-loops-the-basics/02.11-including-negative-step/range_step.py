# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.11 Looping over a Range with a Step

# Code 2.11.1
for minute in range(0, 60, 15):
    print(f"    check at minute {minute}")

for seconds in range(10, 0, -3):
    print(f"    T-minus {seconds}")
