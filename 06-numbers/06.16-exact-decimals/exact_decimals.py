# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.16 Exact Decimal Arithmetic

# Code 6.16.1
from decimal import Decimal

float_equal = 0.1 + 0.2 == 0.3
print(f"float: {'equal' if float_equal else 'not equal'}")

decimal_equal = Decimal("0.1") + Decimal("0.2") == Decimal("0.3")
print(f"decimal: {'equal' if decimal_equal else 'not equal'}")

price = Decimal("19.99")
subtotal = price * 3
print(f"subtotal: {subtotal}")
