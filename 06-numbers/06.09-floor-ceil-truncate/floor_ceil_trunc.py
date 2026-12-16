# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.9 Directed Rounding

# Code 6.9.1
import math

# loyalty points: one point for every full dollar spent (round down)
order_total = 89.95
points = math.floor(order_total)

# carrier billing: every started kilogram is charged (round up)
package_kg = 3.1
billable_kg = math.ceil(package_kg)

# price drop in whole dollars, without overstating it (toward zero)
price_change = -14.75
whole_dollars = math.trunc(price_change)

# packing: 23 items, at most 10 to a box (division, rounded up)
items = 23
per_box = 10
boxes = math.ceil(items / per_box)

print(f"points earned: {points}")
print(f"billable weight: {billable_kg} kg")
print(f"price change: {whole_dollars} dollars")
print(f"boxes needed: {boxes}")
