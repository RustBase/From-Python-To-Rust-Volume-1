# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.8 Converting a Value to a String

# Code 8.8.1
length = 120
width = 75.5
grade = "A"

length_text = str(length)
width_text = str(width)
grade_text = str(grade)

print(f"Table spec: {length_text} x {width_text} cm, grade {grade_text}")
# text can be measured, which a number cannot
print(f"The length has {len(length_text)} digits")
