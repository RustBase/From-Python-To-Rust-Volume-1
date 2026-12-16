# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.4 Ignoring a Value

# Code 3.4.1
# the region is no longer used, but callers still pass it
def shipping_fee(total, _region):
    if total >= 50:
        return 0
    return 5


def send_ping():
    print("ping")
    return 200


print(f"fee: {shipping_fee(20, 'north')}")

# the status code is not needed
_ = send_ping()
