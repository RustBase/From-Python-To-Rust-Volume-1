# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.1 Choosing an Integer Type

# Code 6.1.1
red = 200
file_size = 5_000_000_000
offset = -40
index = 2

print(f"red: {red}, file_size: {file_size}, offset: {offset}, index: {index}")
print(f"u8 holds 0 to {2**8 - 1}")
print(f"i32 holds {-2**31} to {2**31 - 1}")
print(f"u64 holds 0 to {2**64 - 1}")
