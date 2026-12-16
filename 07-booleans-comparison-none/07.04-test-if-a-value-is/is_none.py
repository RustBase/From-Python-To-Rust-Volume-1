# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.4 Testing for a Missing Value

# Code 7.4.1
contacts = [
    ("Ana", "ana@example.com"),
    ("Ben", None),
    ("Cy", "cy@example.org"),
]

for index, (name, email) in enumerate(contacts):
    if email is None:
        print(f"    contact {index}: {name}, no email on file")
    else:
        print(f"    contact {index}: {name}, has an email")
