---
id: c-count-vowels
title: Count Vowels in a C String
language: c
difficulty: beginner
tags:
  - c
  - strings
  - loops
---

# Prompt

Implement `count_vowels` so it returns the number of vowels in a null-terminated
C string. Treat uppercase and lowercase vowels as matches.

# Starter Files

`src/main.c`

```c
#include <ctype.h>
#include <stdio.h>

int count_vowels(const char *input) {
    return 0;
}
```

# Tests

```c
assert(count_vowels("Forge") == 2);
assert(count_vowels("SYSTEMS") == 1);
assert(count_vowels("") == 0);
```

# Hints

1. Stop when you reach the `'\0'` terminator.
2. `tolower` can simplify comparisons.
3. Keep a running counter and return it after the loop.

