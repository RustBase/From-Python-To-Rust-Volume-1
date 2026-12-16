# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.7 Slicing a String

# Code 10.7.1
line = "2026-11-04 ERROR disk full"

date = line[:10]
level = line[11:16]
message = line[17:]
last_four = line[-4:]

print(f"date: {date}")
print(f"level: {level}")
print(f"message: {message}")
print(f"last_four: {last_four}")

# Code 10.7.4
title = "東京から京都へ"

tokyo = title[:2]
kyoto = title[4:6]
rest = title[4:100]

print(f"tokyo: {tokyo}")
print(f"kyoto: {kyoto}")
print(f"rest: {rest}")
