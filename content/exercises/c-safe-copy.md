---
id: c-safe-copy
title: Copy into a Fixed Buffer
language: c
difficulty: intermediate
tags:
  - c
  - buffers
  - strings
  - safety
---

# Prompt

Implement `copy_label` so it copies a source string into a destination buffer,
always writes a null terminator when capacity is greater than zero, and returns
the number of characters copied.

# Starter Files

`src/main.c`

```c
#include <stddef.h>

size_t copy_label(char *dest, size_t capacity, const char *src) {
    return 0;
}
```

# Tests

```c
char buffer[6];
assert(copy_label(buffer, sizeof buffer, "Forge") == 5);
assert(strcmp(buffer, "Forge") == 0);

assert(copy_label(buffer, sizeof buffer, "Systems") == 5);
assert(strcmp(buffer, "Syste") == 0);

assert(copy_label(buffer, 0, "No write") == 0);
```

# Hints

1. A buffer with capacity `0` cannot receive even the terminator.
2. Leave one byte for `'\0'`.
3. Stop when the source ends or the destination has no more room.
4. Return the number of non-terminator characters copied.
