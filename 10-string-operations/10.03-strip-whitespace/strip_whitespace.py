# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.3 Trimming Whitespace

# Code 10.3.1
name = "   John Smith  "
line = "John Smith\r\n"

print(f"both ends: [{name.strip()}]")
print(f"start: [{name.lstrip()}]")
print(f"end: [{name.rstrip()}]")
print(f"line end: [{line.rstrip()}]")

# Code 10.3.3
banner = "==[ Disk full ]=="
code = "000123"
price = "3.1400"

# each argument is a set of characters
print(f"banner: {banner.strip('=[] ')}")
print(f"code: {code.lstrip('0')}")
print(f"price: {price.rstrip('0')}")

# Code 10.3.5
files = ["test_login.py", "conftest.py"]

for index, name in enumerate(files):
    if name.startswith("test_"):
        rest = name.removeprefix("test_")
        print(f"    file {index}: test, {rest}")
    else:
        print(f"    file {index}: not a test, {name}")
    stem = name.removesuffix(".py")
    print(f"    file {index}: stem {stem}")
