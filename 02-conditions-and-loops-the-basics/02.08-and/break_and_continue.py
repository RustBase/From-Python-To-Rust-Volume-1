# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.8 Break and Continue

# Code 2.8.1
lines = ["# settings", "load config", "", "start server", "END", "never read"]

for index, line in enumerate(lines):
    if not line or line.startswith("#"):
        print(f"    line {index}: continue, blank or comment")
        continue
    if line == "END":
        print(f"    line {index}: break, END reached")
        break
    print(f"    line {index}: run {line}")
