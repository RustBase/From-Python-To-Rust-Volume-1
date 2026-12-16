# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

"""Helpers for a shop's price labels."""

# Recipe 3.5 Comments and docstrings


# Code 3.5.1
def whole_dollars(cents):
    """Return the whole dollars in a price given in cents."""
    # integer division drops the cents
    return cents // 100


print(f"1999 cents: {whole_dollars(1999)} dollars")
print(f"5 cents: {whole_dollars(5)} dollars")
