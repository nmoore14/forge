---
id: c-average-readings
title: Average Sensor Readings
language: c
difficulty: beginner
tags:
  - c
  - arrays
  - functions
---

# Prompt

Implement `average_reading` so it returns the arithmetic mean of an array of
integer readings. Return `0.0` when the input pointer is `NULL` or the length is
zero.

# Starter Files

`src/main.c`

```c
#include <stddef.h>

double average_reading(const int *readings, size_t length) {
    return 0.0;
}
```

# Tests

```c
int readings[] = {10, 20, 30};
assert(average_reading(readings, 3) == 20.0);
assert(average_reading(readings, 1) == 10.0);
assert(average_reading(NULL, 3) == 0.0);
assert(average_reading(readings, 0) == 0.0);
```

# Hints

1. Check invalid inputs before reading through the pointer.
2. Accumulate into a `double` or cast before division.
3. Divide the total by `length` after the loop.
