# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.6 Scope Rules

# Code 3.6.1
scores = [72, 91, 85]
total = 0

for score in scores:
    total += score

# score still exists after the loop
print(f"total: {total}, last seen: {score}")

if total > 200:
    status = "passed"
else:
    status = "failed"

# status was created inside the if
print(f"status: {status}")
