# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.13 Boolean Conditions

# Code 4.13.1
jobs_waiting = 3
errors = 0
paused = False

if jobs_waiting:
    print(f"jobs waiting: {jobs_waiting}")

if errors:
    print(f"errors: {errors}")
else:
    print("no errors")

if not paused:
    print("queue is running")
