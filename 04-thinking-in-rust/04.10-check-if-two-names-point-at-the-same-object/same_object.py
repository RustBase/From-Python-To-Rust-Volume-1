# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.10 Testing Object Identity

# Code 4.10.1
price = 2.5
# a second name for the same object
also = price
# a separate object with an equal value
other = float("2.5")

if price == other:
    print("price and other hold equal values")
if price is also:
    print("price and also are the same object")
if price is not other:
    print("price and other are different objects")
