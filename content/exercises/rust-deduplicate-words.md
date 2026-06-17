---
id: rust-deduplicate-words
title: Deduplicate Words
language: rust
difficulty: intermediate
tags:
  - rust
  - strings
  - collections
  - ownership
---

# Prompt

Implement `deduplicate_words` so it returns unique words in first-seen order.
Matching should be case-sensitive, and the returned words should be owned
`String` values.

# Starter Files

`src/lib.rs`

```rust
pub fn deduplicate_words(input: &str) -> Vec<String> {
    Vec::new()
}
```

# Tests

```rust
assert_eq!(
    deduplicate_words("forge rust forge c"),
    vec!["forge".to_string(), "rust".to_string(), "c".to_string()]
);
assert_eq!(deduplicate_words("Rust rust"), vec!["Rust".to_string(), "rust".to_string()]);
assert!(deduplicate_words("   ").is_empty());
```

# Hints

1. `split_whitespace` gives borrowed word slices.
2. A `HashSet` can track which words have already appeared.
3. Push a `String` only when the word is seen for the first time.
