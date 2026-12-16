# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 5.3 Nested Unpacking and Ignored Fields

# Code 5.3.1
place = ("Oslo", (59.91, 10.75), "NO", 709000)

# the parentheses follow the data, and _ skips the country code
city, (lat, lon), _, population = place
print(f"{city}: lat {lat}, lon {lon}, population {population}")

# both ends, and the middle is gathered and ignored
first, *_, last = place
print(f"first: {first}, last: {last}")
