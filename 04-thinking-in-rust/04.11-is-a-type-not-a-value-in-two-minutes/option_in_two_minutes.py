# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.11 Optional Values

# Code 4.11.1
def age_of(name):
    if name == "Mary":
        return 36
    return None


for index, name in enumerate(["Mary", "John"]):
    age = age_of(name)
    if age is not None:
        print(f"    name {index}: {name} is {age}")
    else:
        print(f"    name {index}: {name} not found")
