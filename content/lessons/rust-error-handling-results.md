---
id: rust-error-handling-results
title: Recoverable Errors with Result
language: rust
difficulty: intermediate
tags:
  - rust
  - errors
  - result
---

# Concept

Rust separates recoverable errors from crashes. A function that can fail returns
`Result<T, E>`, forcing the caller to decide whether to handle the error, pass it
up with `?`, or convert it into a clearer domain error.

The goal is not to remove failure. The goal is to make failure visible at the
boundary where a decision can be made.

# Examples

```rust
use std::fs;
use std::io;

fn read_config(path: &str) -> Result<String, io::Error> {
    let contents = fs::read_to_string(path)?;
    Ok(contents)
}

fn main() {
    match read_config("forge.toml") {
        Ok(contents) => println!("{contents}"),
        Err(error) => eprintln!("could not read config: {error}"),
    }
}
```

# Quiz

1. What does the `?` operator do when `read_to_string` returns `Err`?
2. Why does `read_config` return `Result<String, io::Error>` instead of `String`?
3. Where is the user-facing error message chosen?
4. What would change if the program wanted to keep running with defaults?

# Summary

Use `Result` when a caller can make a useful choice after failure. Keep low-level
errors close to the code that detects them, and translate them into user-facing
messages at application boundaries.
