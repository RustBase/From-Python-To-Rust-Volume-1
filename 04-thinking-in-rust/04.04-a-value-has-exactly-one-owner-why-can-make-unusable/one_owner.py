# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.4 Single Ownership

# Code 4.4.1
name = "Ana"
print(f"name: {name}")

# a second name for the same text
archived = name
print(f"archived: {archived}")

# name can still be used here
