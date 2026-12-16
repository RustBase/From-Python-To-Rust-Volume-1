# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.6 String Length

# Code 8.6.1
words = ["tea", "日本", "𠮷"]

for index, word in enumerate(words):
    # characters: Python's len counts code points
    char_count = len(word)
    # bytes: encode first, then count
    byte_count = len(word.encode("utf-8"))
    print(f"    word {index}: {word}, chars {char_count}, bytes {byte_count}")
