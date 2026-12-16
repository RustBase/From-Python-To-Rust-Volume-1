# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.3 Handling Integer Overflow

# Code 6.3.1
balance = 50_000
price = 1_000_000
quantity = 4_295

# a Python int has no upper limit, so the total is exact
total = price * quantity
verdict = "approved" if total <= balance else "refused"
print(f"total: {total}, purchase: {verdict}")
