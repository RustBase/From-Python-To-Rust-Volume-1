# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.2 Modifying a String in Place

# Code 10.2.1
items = ["tea", "milk", "rice"]

parts = ["Shopping list"]
parts.append(":")
for item in items:
    parts.append("\n")
    parts.append("- ")
    parts.append(item)
report = "".join(parts)

print(report)

# Code 10.2.3
status = "disk full!"

status = "WARN: " + status
print(f"status: {status}")

if status:
    last = status[-1]
    status = status[:-1]
    print(f"removed: {last}")
else:
    print("removed: nothing")
print(f"status: {status}")

status = status[:4]
print(f"status: {status}")

status = ""
print(f"length: {len(status)}")
