---
id: rust-sum-even
title: Sum Even Numbers
language: rust
difficulty: beginner
tags:
  - rust
  - iterators
  - functions
---

# Prompt

Implement `sum_even` so it returns the sum of all even numbers in the input
slice.

# Starter Files

`src/lib.rs`

```rust
pub fn sum_even(values: &[i32]) -> i32 {
    0
}
```

# Tests

```rust
assert_eq!(sum_even(&[1, 2, 3, 4]), 6);
assert_eq!(sum_even(&[7, 9]), 0);
assert_eq!(sum_even(&[-2, 3, 8]), 6);
```

# Hints

1. Borrow the slice instead of taking ownership.
2. `% 2 == 0` identifies even integers.
3. Try an iterator chain or a simple loop.

