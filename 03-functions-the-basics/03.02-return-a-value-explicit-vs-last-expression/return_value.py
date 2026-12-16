# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.2 Returning a Value

# Code 3.2.1
def shipping(total, weight_kg):
    if total >= 50:
        return 0
    return 5 + 2 * weight_kg


print(f"order 60: shipping {shipping(60, 3)}")
print(f"order 20: shipping {shipping(20, 3)}")
