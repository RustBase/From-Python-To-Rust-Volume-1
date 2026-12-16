# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.7 Cloning a Value

# Code 4.7.1
usual = "rust"
draft = usual
# += builds a new str, usual is untouched
draft += ", beginner"

print(f"usual: {usual}")
print(f"draft: {draft}")
