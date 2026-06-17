---
id: c-basics-hello-memory
title: Hello, Memory
language: c
difficulty: beginner
tags:
  - c
  - memory
  - compiling
---

# Concept

C programs make memory and program layout visible early. This lesson introduces
`main`, headers, stack variables, and why the compiler needs declarations before
it can trust a program.

# Examples

```c
#include <stdio.h>

int main(void) {
    int answer = 42;
    printf("answer = %d\n", answer);
    return 0;
}
```

# Quiz

1. What does `#include <stdio.h>` make available?
2. Why does `main` return an integer?
3. Where does the local variable `answer` live while `main` is running?

# Summary

C rewards precise mental models. Start by noticing what the compiler must know,
what your program owns, and when values exist.

