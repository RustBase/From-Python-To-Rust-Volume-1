# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.1 Testing for an Empty Collection

# Code 7.1.1
inbox = ["Reset password", "Refund order 118"]
drafts = []
search = ""

if inbox:
    print(f"inbox: {len(inbox)} to answer")
else:
    print("inbox: nothing to answer")

if not drafts:
    print("drafts: none")

if not search:
    print("search: showing every ticket")
