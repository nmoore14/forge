---
id: c-pointers-and-bounds
title: Pointers, Bounds, and Trust
language: c
difficulty: intermediate
tags:
  - c
  - pointers
  - arrays
  - safety
---

# Concept

A C pointer names a memory location, but it does not carry the size of the
region it points into. When a function receives a pointer, it also needs a
trustworthy rule for how far it may read or write.

That rule might be an explicit length, a sentinel such as `'\0'`, or a fixed
protocol. Bugs appear when the pointer and the rule disagree.

# Examples

```c
#include <stddef.h>

int sum_array(const int *values, size_t length) {
    int total = 0;

    for (size_t index = 0; index < length; index++) {
        total += values[index];
    }

    return total;
}
```

# Quiz

1. Why does `sum_array` need both `values` and `length`?
2. What can go wrong if `length` is larger than the allocation?
3. Why is `size_t` a better type than `int` for an array length?
4. What precondition should the caller satisfy before passing `values`?

# Summary

C pointer safety starts with a contract. Every pointer-based function should make
the valid range obvious, then check or preserve that range before reading and
writing.
