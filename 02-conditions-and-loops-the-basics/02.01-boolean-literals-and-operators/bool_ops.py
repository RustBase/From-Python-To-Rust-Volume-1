# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 2.1 Boolean Literals and Operators

# Code 2.1.1
is_admin = False
is_owner = True
is_locked = False

can_edit = (is_admin or is_owner) and not is_locked
can_delete = is_admin and not is_locked

print(f"can edit: {can_edit}")
print(f"can delete: {can_delete}")
