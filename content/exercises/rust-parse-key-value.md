---
id: rust-parse-key-value
title: Parse Key Value Lines
language: rust
difficulty: intermediate
tags:
  - rust
  - parsing
  - result
  - strings
---

# Prompt

Implement `parse_key_value` so it accepts lines shaped like `key=value`, trims
surrounding whitespace, and rejects empty keys or missing separators.

# Starter Files

`src/lib.rs`

```rust
pub fn parse_key_value(line: &str) -> Result<(String, String), String> {
    Ok((String::new(), String::new()))
}
```

# Tests

```rust
assert_eq!(
    parse_key_value("host = localhost"),
    Ok(("host".to_string(), "localhost".to_string()))
);
assert_eq!(
    parse_key_value("mode=debug"),
    Ok(("mode".to_string(), "debug".to_string()))
);
assert!(parse_key_value("=missing").unwrap_err().contains("key"));
assert!(parse_key_value("missing").unwrap_err().contains("="));
```

# Hints

1. `split_once('=')` separates the first key/value pair.
2. Trim both sides after splitting.
3. Return an error before allocating when the key is empty.
