# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.5 While Loops

# Code 2.5.1
balance = 100
years = 0

while balance < 200:
    balance += balance // 10
    years += 1

print(f"{years} years, balance {balance}")
