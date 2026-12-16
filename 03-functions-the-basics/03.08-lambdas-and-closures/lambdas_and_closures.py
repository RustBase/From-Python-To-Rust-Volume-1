# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.8 Lambdas and Closures

# Code 3.8.1
double = lambda num: num * 2
print(f"double(21) = {double(21)}")

limit = 100
# the lambda uses limit from the code around it
is_over = lambda price: price > limit

for index, price in enumerate([120, 45, 300, 80]):
    if is_over(price):
        print(f"    price {index}: {price} is over the limit")
