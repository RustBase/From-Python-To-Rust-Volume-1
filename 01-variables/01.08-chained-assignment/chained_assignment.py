# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 1.8 Chained Assignment

# Code 1.8.1
# both names are bound to 0
home = away = 0
print(f"home={home} away={away}")

# only home changes
home += 1
print(f"home={home} away={away}")
