# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

import sys

# Code 9.5.1
items = ["tea", "milk", "rice"]

print("order:", len(items), "items")
print(*items, sep=", ")
print("packing", end="... ")
print("done")

# Code 9.5.3
readings = ["12", "oops", "30"]
total = 0

for index, reading in enumerate(readings):
    try:
        value = int(reading)
    except ValueError:
        print(f"    reading {index}: skipping {reading}", file=sys.stderr)
        continue
    total += value
    print(f"    reading {index}: kept {value}")

print(f"total: {total}")

# Watch out: the separator goes into the format string
assert "-".join(["1", "2", "3"]) == "1-2-3"
