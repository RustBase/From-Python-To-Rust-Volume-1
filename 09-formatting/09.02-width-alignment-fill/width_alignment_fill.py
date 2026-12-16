# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 9.2 Padding and Alignment
# Code 9.2.1
title = "stock"
name = "kiwi"
qty = 12

# right, left and center in 10 characters
print(f"[{title:>10}]")
print(f"[{title:<10}]")
print(f"[{title:^10}]")
# no alignment: text goes left, numbers go right
print(f"[{name:6}|{qty:6}]")

# Code 9.2.3
stock = [("apple", 3), ("kiwi", 12), ("blackcurrant", 150)]

width = 0
for name, qty in stock:
    width = max(width, len(name))

print(f"{' stock ':*^{width + 6}}")
for name, qty in stock:
    print(f"{name:<{width}} {qty:>5}")
print(f"{'':-<{width + 6}}")

# Code 9.2.5
frame = 7
hours = 9
minutes = 5
balance = -42
offset = "-42"

print(f"frame_{frame:04}.png")
print(f"time: {hours:02}:{minutes:02}")
print(f"balance: {balance:05}")
print(f"offset: {offset.zfill(5)}")
