# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.6 Changing Case

# Code 10.6.1
email = "Mary@Example.COM"
country = "gb"

stored = email.lower()
shown = country.upper()

print(f"stored: {stored}")
print(f"shown: {shown}")
print(f"email: {email}")

# Code 10.6.3
expected = "yes"
extension = "PNG"

for index, answer in enumerate(["Yes", "YES", "no"]):
    if answer.lower() == expected.lower():
        print(f"    answer {index}: {answer}, agreed")
    else:
        print(f"    answer {index}: {answer}, declined")

kind = "image" if extension.lower() == "png" else "other"
print(f"extension {extension}: {kind}")
