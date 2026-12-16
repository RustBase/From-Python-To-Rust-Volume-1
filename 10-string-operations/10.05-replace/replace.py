# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.5 Replacing and Splitting

# Code 10.5.1
line = "error: disk full; error: retry later"
stamp = "2024-01-15-report"

softer = line.replace("error", "warning")
# the third argument stops after two replacements
date = stamp.replace("-", "/", 2)

print(f"softer: {softer}")
print(f"date: {date}")
print(f"line: {line}")

# Code 10.5.3
for index, line in enumerate(["retries=3", "name=a=b", "verbose"]):
    key, sep, value = line.partition("=")
    if sep:
        print(f"    line {index}: {key} -> [{value}]")
    else:
        print(f"    line {index}: {line}, no value")

stem, sep, extension = "archive.tar.gz".rpartition(".")
if sep:
    print(f"stem: {stem}, extension: {extension}")
else:
    print("no extension")
