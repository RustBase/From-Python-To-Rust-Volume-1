# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.2 Static Type Checking

# Code 4.2.1
def total_cents(price: int, shipping: int) -> int:
    return price + shipping


print(f"total: {total_cents(250, 120)}")
# the hints say int, and nothing stops two strings
print(f"total: {total_cents('250', '120')}")
