# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.7 Ordering Comparisons

# Code 5.7.1
installed = (1, 9, 4)
latest = (1, 10, 0)
previous = (1, 8, 7)
required = (1, 9, 4)

# less than
if installed < latest:
    print(f"update available: {latest}")

# equal to
if installed == required:
    print(f"matches the required version {required}")

# greater than
if installed > previous:
    print(f"newer than {previous}")

print(f"older version: {min(installed, latest)}")
print(f"later release date: {max([2026, 11, 2], [2026, 11, 14])}")
