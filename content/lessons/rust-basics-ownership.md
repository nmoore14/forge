---
id: rust-basics-ownership
title: Ownership Before Borrowing
language: rust
difficulty: beginner
tags:
  - rust
  - ownership
  - memory-safety
---

# Concept

Rust tracks which binding owns a value. Ownership lets Rust free memory at a
predictable point without a garbage collector.

# Examples

```rust
fn main() {
    let name = String::from("Forge");
    greet(&name);
    println!("{name}");
}

fn greet(value: &str) {
    println!("Hello, {value}");
}
```

# Quiz

1. Which binding owns the `String`?
2. Why does `greet` accept `&str` instead of `String`?
3. When can `name` be used after the function call?

# Summary

Ownership is Rust's central feedback loop: move values when ownership should
change, borrow values when code only needs temporary access.

