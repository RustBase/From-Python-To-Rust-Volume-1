# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 10.4 Searching Within a String

# Code 10.4.1
lines = [
    "draft: check the fan",
    "2026-11-03 ERROR disk full",
    "2026-11-04 backup done",
]

for index, line in enumerate(lines):
    if line.startswith("draft"):
        print(f"    line {index}: skip, {line}")
    elif "ERROR" in line:
        print(f"    line {index}: alert, {line}")
    elif line.endswith("done"):
        print(f"    line {index}: ok, {line}")

# Code 10.4.3
line = "2026-11-03 ERROR disk full"

for index, word in enumerate(["ERROR", "WARN"]):
    pos = line.find(word)
    if pos != -1:
        print(f"    word {index}: {word} at {pos}, then {line[pos:]}")
    else:
        print(f"    word {index}: {word} not found")

path = "logs/2026/app.log"
slash = path.rfind("/")
if slash != -1:
    print(f"file: {path[slash + 1:]}")
else:
    print(f"file: {path}")

# Code 10.4.5
text = "the cat sat on the mat with the hat"

the_count = text.count("the")
at_count = text.count("at")
ana_count = "banana".count("ana")

print(f"the: {the_count}")
print(f"at: {at_count}")
print(f"ana in banana: {ana_count}")
