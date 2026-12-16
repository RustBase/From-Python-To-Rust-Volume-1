# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.2 Conditional Branching

# Code 2.2.1
level = 42

if level < 20:
    print(f"level {level}%: low, plug in")
elif level < 100:
    print(f"level {level}%: ok")
else:
    print(f"level {level}%: full")
