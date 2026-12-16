# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 1.6 Deferred Initialization

# Code 1.6.1
weight = 3.5

if weight < 1.0:
    band = "small"
elif weight < 5.0:
    band = "medium"
else:
    band = "large"

print(f"{weight} kg: {band}")
