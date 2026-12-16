# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Code 9.3.1
temperature = 21.456
change = 1.2
low = -0.75
places = 1

print(f"temperature: {temperature:.2f}")
print(f"whole: {temperature:.0f}")
print(f"setting: {temperature:.{places}f}")
print(f"change: {change:+.2f}")
print(f"low: {low:+.2f}")

# Code 9.3.3
register = 173

print(f"hex: {register:x} {register:X} {hex(register)}")
print(f"octal: {register:o} {oct(register)}")
print(f"binary: {register:b} {bin(register)}")

# Code 9.3.5
capacitance = 4.7e-11
charge = 1.602e-19

print(f"capacitance: {capacitance:.2e}")
print(f"charge: {charge:.3e}")
print(f"charge: {charge:.3E}")
