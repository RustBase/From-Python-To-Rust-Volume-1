# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 6.13 Bitwise Operations and Shifts

# Code 6.13.1
READ = 0b100
WRITE = 0b010
EXEC = 0b001

perms = READ | WRITE
print(f"perms: {bin(perms)}")
print(f"write: {'yes' if perms & WRITE != 0 else 'no'}")

# clear the write bit
perms &= ~WRITE
print(f"clear: {bin(perms)}")

# flip the execute bit
perms ^= EXEC
print(f"toggle: {bin(perms)}")

print(f"bits set: {perms.bit_count()}")
print(f"left shift: {perms << 3}, right shift: {perms >> 1}")
