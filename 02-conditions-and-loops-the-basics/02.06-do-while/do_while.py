# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.6 Loops That Run at Least Once

# Code 2.6.1
num = 1
step = 0
print(f"start: {num}")

while True:
    step += 1
    if num % 2 == 0:
        num = num // 2
    else:
        num = 3 * num + 1
    print(f"    step {step}: {num}")
    if num == 1:
        print(f"    break: back at 1 after {step} steps")
        break
