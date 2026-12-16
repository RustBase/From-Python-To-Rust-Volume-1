# Copyright (c) 2026 ToRust
# SPDX-License-Identifier: MIT

# Recipe 7.7 Matching a Value Against Several Patterns

# Code 7.7.1
code = 302
is_redirect = code in (301, 302, 307, 308)
is_success = 200 <= code <= 299

# a range with an extra condition
status = 404
is_other_client_error = 400 <= status <= 499 and status != 404

letter = "e"
is_vowel = letter in "aeiou"

print(f"redirect: {is_redirect}")
print(f"success: {is_success}")
print(f"other client error: {is_other_client_error}")
print(f"vowel: {is_vowel}")
