# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 1.2 Declaring a Variable

# Code 1.2.1
city = "Lisbon"
temperature = 21.5
readings = 4
# a type hint, for tools and readers
humidity: int = 63

print(f"{city}: {temperature} C from {readings} readings, humidity {humidity}%")
