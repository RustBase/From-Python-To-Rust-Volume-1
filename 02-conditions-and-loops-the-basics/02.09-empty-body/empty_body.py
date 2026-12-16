# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.9 Empty Blocks

# Code 2.9.1
events = ["click", "hover", "key"]
handled = 0

for index, event in enumerate(events):
    if event == "hover":
        # ignored on purpose
        pass
    elif event == "click":
        print(f"    event {index}: click, open menu")
        handled += 1
    else:
        print(f"    event {index}: key, type letter")
        handled += 1

print(f"handled {handled} of {len(events)} events")
