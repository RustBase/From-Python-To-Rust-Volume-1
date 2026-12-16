# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.7 Indexing a Character

# Code 8.7.1
word = "日本語"

for index, position in enumerate([0, 2, 5]):
    try:
        ch = word[position]
        print(f"    try {index}: position {position} is {ch}")
    except IndexError:
        print(f"    try {index}: position {position}, no character")
