---
id: rust-parse-port
title: Parse a TCP Port
language: rust
difficulty: intermediate
tags:
  - rust
  - result
  - parsing
---

# Prompt

Implement `parse_port` so it trims the input, parses a `u16`, and rejects port
zero with a helpful error string.

# Starter Files

`src/lib.rs`

```rust
pub fn parse_port(input: &str) -> Result<u16, String> {
    Ok(0)
}
```

# Tests

```rust
assert_eq!(parse_port("8080"), Ok(8080));
assert_eq!(parse_port("  443  "), Ok(443));
assert!(parse_port("0").unwrap_err().contains("zero"));
assert!(parse_port("abc").is_err());
assert!(parse_port("70000").is_err());
```

# Hints

1. `trim` removes surrounding whitespace without allocating.
2. `str::parse::<u16>()` already rejects negative and out-of-range values.
3. Use `map_err` to convert the parse error into a `String`.
4. Check for zero after parsing succeeds.
