---
id: rust-traits-for-boundaries
title: Traits for Boundaries
language: rust
difficulty: intermediate
tags:
  - rust
  - traits
  - design
  - testing
---

# Concept

A trait names behavior without choosing one concrete implementation. Traits are
most useful at boundaries: storage, clocks, command runners, parsers, and other
places where production code and tests need different implementations.

Use a trait when code needs a capability. Keep the trait small so each
implementation has a clear contract.

# Examples

```rust
trait KeyValueStore {
    fn get(&self, key: &str) -> Option<String>;
    fn put(&mut self, key: &str, value: String);
}

fn remember_last_workspace(
    store: &mut impl KeyValueStore,
    path: String,
) {
    store.put("last_workspace", path);
}
```

# Quiz

1. What behavior does `KeyValueStore` promise?
2. Why does `put` take `&mut self`?
3. How could a test implement this trait without touching the filesystem?
4. When would a generic `impl Trait` parameter be simpler than a trait object?

# Summary

Traits are design tools, not just language features. Use them to name small
capabilities at the edge of a system, then test the core logic with simple
implementations.
