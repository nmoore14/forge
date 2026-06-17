---
id: c-range-contains
title: Preserve a Range Invariant
language: c
difficulty: intermediate
tags:
  - c
  - structs
  - invariants
---

# Prompt

Implement `range_contains` so it returns whether a value is inside an inclusive
range. Treat a range as invalid when `start > end`, and return `0` for invalid
ranges.

# Starter Files

`src/main.c`

```c
typedef struct {
    int start;
    int end;
} Range;

int range_contains(Range range, int value) {
    return 0;
}
```

# Tests

```c
Range normal = { .start = 3, .end = 8 };
assert(range_contains(normal, 3) == 1);
assert(range_contains(normal, 6) == 1);
assert(range_contains(normal, 9) == 0);

Range invalid = { .start = 8, .end = 3 };
assert(range_contains(invalid, 6) == 0);
```

# Hints

1. Check the invariant before checking the value.
2. Inclusive ranges accept both endpoints.
3. Return `1` for true and `0` for false.
