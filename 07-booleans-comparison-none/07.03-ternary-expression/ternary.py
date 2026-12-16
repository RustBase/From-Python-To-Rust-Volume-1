# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.3 Ternary Expressions

# Code 7.3.1
stock = 0
items = 3

status = "in stock" if stock > 0 else "sold out"
noun = "item" if items == 1 else "items"

print(f"status: {status}")
print(f"cart: {items} {noun}")

# Code 7.3.3
orders = [(80, True), (80, False), (35, True), (20, False)]

for index, (total, member) in enumerate(orders):
    # a chain: the second ternary is the else value of the first
    size = "large" if total >= 50 else "medium" if total >= 30 else "small"
    # a ternary in each branch of another one
    fee = (0 if member else 4) if total >= 50 else (5 if member else 9)
    print(f"    order {index}: {total}, {size}, fee {fee}")
