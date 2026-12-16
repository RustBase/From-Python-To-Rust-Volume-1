# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.1 String Literals

# Code 8.1.1
# single quotes
greeting = 'Hello'
# double quotes: the apostrophe needs no escape
shop = "Mary's café"
# single quotes: the double quotes need no escape
quote = 'She said "hi"'
# triple quotes: the same str again
title = """Menu"""
# the usual escapes, and a Unicode escape with four digits
row = "tea\t2.50"
name = "caf\u00e9"
# one character is a str of length one
initial = 'M'

print(f"greeting: {greeting}")
print(f"shop: {shop}")
print(f"quote: {quote}")
print(f"title: {title}")
print(f"row: {row}")
print(f"name: {name}")
print(f"initial: {initial}")
