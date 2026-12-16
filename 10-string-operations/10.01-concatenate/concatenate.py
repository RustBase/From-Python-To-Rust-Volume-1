# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.1 Joining and Repeating Strings

# Code 10.1.1
first = "John"
last = "Smith"
city = "London"
room = 7

full = first + " " + last
label = f"{full}, {city}"
door = f"Room {room}"

print(f"full: {full}")
print(f"label: {label}")
print(f"door: {door}")

# Code 10.1.3
title = "Monthly report"

underline = "=" * len(title)
rule = "-" * 40

print(title)
print(underline)
print(rule)
