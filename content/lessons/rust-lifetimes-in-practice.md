---
id: rust-lifetimes-in-practice
title: Lifetimes in Practice
language: rust
difficulty: intermediate
tags:
  - rust
  - lifetimes
  - borrowing
  - references
---

# Concept

A lifetime describes how long a reference is valid. Most lifetimes are inferred,
but they become visible when a return value borrows from an input or when a
struct stores references.

Lifetime annotations do not extend how long data lives. They describe a
relationship the compiler must verify.

# Examples

```rust
fn first_word<'a>(line: &'a str) -> &'a str {
    line.split_whitespace().next().unwrap_or("")
}

struct Match<'a> {
    line: &'a str,
    index: usize,
}

fn find_match<'a>(line: &'a str, query: &str) -> Option<Match<'a>> {
    line.find(query).map(|index| Match { line, index })
}
```

# Quiz

1. Why does `first_word` return a slice tied to the input lifetime?
2. Does `'a` make `line` live longer?
3. Why does `Match` need a lifetime parameter?
4. What would change if `Match` owned a `String` instead of borrowing `&str`?

# Summary

Read lifetime annotations as relationships between borrowed values. When code
returns or stores references, the annotation tells Rust which input must remain
alive for the borrowed output to be valid.
