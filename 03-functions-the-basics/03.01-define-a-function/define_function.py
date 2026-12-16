# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.1 Defining a Function

# Code 3.1.1
# without type hints
def area(width, height):
    return width * height


# with type hints, which are read by tools and not checked at runtime
def perimeter(width: int, height: int) -> int:
    return 2 * (width + height)


width = 4
height = 3

print(f"area: {area(width, height)}")
print(f"perimeter: {perimeter(width, height)}")
