# From Python to Rust, Volume 1: Values and Text

The programs for Volume 1 of the cookbook *From Python to Rust*. Each of the 101 recipes has a folder with two complete programs, one in Rust and one in Python, that do the same job.

## What you need

- Rust 1.99 or later (2024 edition), from <https://rustup.rs>
- Python 3.12 or later

## Run a recipe

The whole volume is one Cargo project. Run the Rust program of a recipe from this folder by its number. Recipe 2.4 is `r02-04`:

```
cargo run --bin r02-04
```

The Python program is in the same recipe folder as `main.rs`. Run it with `python` (`py` on Windows) and the path of the `.py` file.

The first build downloads two crates: `num-bigint` for recipe 6.15 and `rust_decimal` for recipe 6.16, with the crates they depend on. The other recipes use only the standard library.

## Chapters

| Chapter | Title | Recipes |
|---|---|---|
| 1 | [Variables](01-variables) | 10 |
| 2 | [Conditions and Loops](02-conditions-and-loops-the-basics) | 13 |
| 3 | [Functions](03-functions-the-basics) | 8 |
| 4 | [Thinking in Rust](04-thinking-in-rust) | 14 |
| 5 | [Tuples and Fixed Size Arrays](05-tuples-and-fixed-size-arrays) | 11 |
| 6 | [Numbers](06-numbers) | 16 |
| 7 | [Comparisons and Optional Values](07-booleans-comparison-none) | 7 |
| 8 | [String Types](08-strings-the-type) | 9 |
| 9 | [Formatting Output](09-formatting) | 5 |
| 10 | [String Operations](10-string-operations) | 8 |

## How the programs relate to the book

Comments such as `Code 2.4.2` give the label of the snippet in the book. Where a recipe has several snippets, one program holds them all. Some Rust programs also contain assertions that check claims made in the recipe; they print nothing when they pass.

Two short programs that stop with a panic on purpose, Code 6.3.3 and Code 10.7.3, are only in the book.

## Corrections

This repository holds the code as printed in the book, and it doesn't take pull requests. If something is wrong, please write to Hello@ToRust.in.

## License

The code is released under the MIT license. See [LICENSE](LICENSE).
