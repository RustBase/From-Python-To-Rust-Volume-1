# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.6 Returning an Optional Value

# Code 7.6.1
def discount_for(code: str) -> float | None:
    if code == "WELCOME":
        return 7.5
    if code == "STAFF":
        return 12.5
    # no return statement here: the function gives back None

for index, code in enumerate(["WELCOME", "SUMMER"]):
    percent = discount_for(code)
    if percent is None:
        print(f"    coupon {index}: {code}, no such coupon")
    else:
        print(f"    coupon {index}: {code}, {percent} percent off")
