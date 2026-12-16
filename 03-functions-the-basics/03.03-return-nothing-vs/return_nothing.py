# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 3.3 Functions Without a Return Value

# Code 3.3.1
def log_event(level, message):
    if not message:
        # nothing to log
        return
    print(f"[{level}] {message}")


log_event("INFO", "started")
log_event("WARN", "")
log_event("WARN", "disk at 91%")
