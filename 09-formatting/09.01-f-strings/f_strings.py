# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 9.1 String Interpolation
# Code 9.1.1
name = "John"
items = 3

print(f"Hello, {name}!")
line = f"{name} bought {items} items"
print(line)
print(f"{{name}} is written in braces")

# Code 9.1.3
first = "John"
last = "Smith"
count = 3

# by order, in the printf style
print("%s has %d items" % (first, count))
# by position, with str.format
print("{0} {1}, or {1}, {0}".format(first, last))
# by name, with str.format
print("{who} has {n} items".format(who=first, n=count))
# an expression, in an f-string
print(f"{first} has {len(first)} letters")
