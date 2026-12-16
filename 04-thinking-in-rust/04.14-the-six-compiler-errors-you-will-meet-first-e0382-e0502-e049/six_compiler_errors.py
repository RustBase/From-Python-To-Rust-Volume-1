# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.14 Six Common Compiler Errors

# Code 4.14.1
title = "Dune"

backup = title
print(f"backup: {backup}, title: {title}")

view = title
print(f"view: {view}")
title += " II"

title += "!"
title += "?"
print(f"changed: {title}")

pages = 300
total = 20.0 + 2.5
print(f"pages: {pages}, total: {total}")
