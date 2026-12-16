# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.10 Returning Multiple Values

# Code 5.10.1
def split_duration(seconds):
    return seconds // 3600, (seconds % 3600) // 60, seconds % 60


# a name for every part
hours, minutes, secs = split_duration(3725)
print(f"duration: {hours}h {minutes}m {secs}s")

# the tuple as one value
parts = split_duration(3725)
print(f"parts: {parts}")

# only the first part
hours, _, _ = split_duration(8130)
print(f"hours only: {hours}h")
