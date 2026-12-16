# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.3 Conditional Expressions

# Code 2.3.1
total = 42
member = True

fee = 0 if total >= 50 else 5

if member:
    tenth = total // 10
    discount = min(tenth, 3)
else:
    discount = 0

print(f"fee: {fee}")
print(f"discount: {discount}")
print(f"due: {total + fee - discount}")
