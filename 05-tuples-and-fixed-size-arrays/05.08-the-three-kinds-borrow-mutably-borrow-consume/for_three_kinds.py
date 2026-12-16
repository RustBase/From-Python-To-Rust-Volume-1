# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.8 Iterating over a Collection

# Code 5.8.1
items = ["apples", "bread", "milk"]
prices = [120, 250, 99]

# read each item
for item in items:
    print(f"    item: {item}")

# change each price in place
for index in range(len(prices)):
    prices[index] += 10
print(f"updated prices: {prices}")

# keep the item with the longest name
longest = ""
for item in items:
    if len(item) > len(longest):
        longest = item
print(f"longest: {longest}")
