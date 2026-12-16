# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.4 Raw Strings

# Code 8.4.1
# backslashes stay as typed
path = r"C:\Users\mary\notes.txt"
# the same text with escapes
escaped = "C:\\Users\\mary\\notes.txt"
# single quotes let the text hold double quotes
log = r'saved "notes.txt" to C:\backup'

print(f"path: {path}")
print(f"escaped: {escaped}")
print(f"log: {log}")
