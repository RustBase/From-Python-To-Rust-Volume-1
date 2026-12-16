# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 8.3 Converting Between Owned Strings and String Slices

# Code 8.3.1
def broadcast(text: str) -> str:
    return text.upper()

owner = "John"
partner = "Mary"
# extend the owner's name
owner += " Smith"

# a second name for the same text
view = owner
print(f"view: {broadcast(view)}")
print(f"partner: {broadcast(partner)}")
print(f"originals: {owner} and {partner}")
