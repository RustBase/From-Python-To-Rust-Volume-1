# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.4 Pattern Matching in Place of Conditional Chains

# Code 2.4.1
code = 302

match code:
    case 200:
        text = "OK"
    case 301 | 302:
        text = "redirect"
    case 404:
        text = "not found"
    case _:
        text = "something else"

print(f"code {code}: {text}")
