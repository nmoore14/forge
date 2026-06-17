---
id: c-structs-and-invariants
title: Structs and Invariants
language: c
difficulty: intermediate
tags:
  - c
  - structs
  - invariants
  - design
---

# Concept

A `struct` groups related fields, but it does not protect them by itself. The
program has to preserve the rules that make the fields meaningful. Those rules
are invariants.

For a buffer type, an invariant might be `length <= capacity`. For a range, it
might be `start <= end`. Good C APIs make those invariants easy to keep by
changing fields through helper functions instead of scattered direct writes.

# Examples

```c
#include <stddef.h>

typedef struct {
    char *data;
    size_t length;
    size_t capacity;
} Buffer;

int buffer_can_append(const Buffer *buffer, size_t extra) {
    return buffer != NULL && extra <= buffer->capacity - buffer->length;
}
```

# Quiz

1. What invariant should every valid `Buffer` preserve?
2. Why should functions accept `const Buffer *` when they only inspect fields?
3. What can go wrong if one call site changes `length` directly?
4. Why is `capacity - length` safer after checking the invariant?

# Summary

C structs are useful boundaries when the code treats them as more than bags of
fields. Name the invariant, preserve it in helper functions, and keep mutation
small enough to audit.
