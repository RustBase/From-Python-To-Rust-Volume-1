# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.1 The Design Principles of Rust

# Code 4.1.1
price = 250
quantity = 3
total = price * quantity
print(f"total: {total} cents")

# a value that may be missing
coupon = None
saved = coupon if coupon is not None else 0
print(f"coupon saves: {saved} cents")

# an operation that may fail
stock = 2
try:
    if quantity > stock:
        raise ValueError("not enough stock")
    print(f"units reserved: {quantity}")
except ValueError as reason:
    print(f"order refused: {reason}")
