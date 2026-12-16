# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.9 Dropping a Variable

# Code 4.9.1
report = "quarterly numbers"
size = len(report)

# the name is removed; the text is freed once nothing refers to it
del report

print(f"size: {size}")
