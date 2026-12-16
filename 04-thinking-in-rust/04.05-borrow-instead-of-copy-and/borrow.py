# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 4.5 Borrowing Instead of Moving

# Code 4.5.1
def broadcast(text):
    print(f"title: {text}")


def add_mark(text):
    # a str cannot change in place, so a new one is returned
    return text + "!"


title = "Rust basics"
broadcast(title)
title = add_mark(title)
broadcast(title)
