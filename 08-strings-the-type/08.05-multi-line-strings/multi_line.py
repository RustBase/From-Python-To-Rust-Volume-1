# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.5 Multiline Strings

# Code 8.5.1
# the backslash after the quotes drops the first newline
help_text = """\
Usage: tidy [options]
  -s  sort lines
  -u  remove duplicates"""

# adjacent literals are joined into one line
note = ("A long sentence written on two source lines "
        "still prints as one line.")

print(help_text)
print(note)
