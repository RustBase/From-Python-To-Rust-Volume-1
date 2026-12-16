# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.12 Looping Backward

# Code 2.12.1
steps = ["fuel", "check", "ignite"]

for index, step in enumerate(reversed(steps)):
    print(f"    undo {index}: {step}")

for count in reversed(range(1, 4)):
    print(f"    countdown: {count}")
