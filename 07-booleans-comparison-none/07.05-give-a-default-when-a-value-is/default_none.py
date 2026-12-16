# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.5 Supplying a Default for a Missing Value

# Code 7.5.1
nickname = None
username = "ana_k"
# zero was set on purpose: do not wait
timeout = 0
retries = None

name = nickname or "guest"
# the first of the two that is present, then the default
handle = nickname or username or "guest"
# `timeout or 30` would give 30 here
wait = timeout if timeout is not None else 30
tries = retries if retries is not None else 3

print(f"name: {name}")
print(f"handle: {handle}")
print(f"wait: {wait}")
print(f"tries: {tries}")
