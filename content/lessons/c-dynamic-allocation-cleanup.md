---
id: c-dynamic-allocation-cleanup
title: Dynamic Allocation and Cleanup
language: c
difficulty: intermediate
tags:
  - c
  - malloc
  - cleanup
  - errors
---

# Concept

Stack variables disappear automatically when a function returns. Heap memory
created with `malloc`, `calloc`, or `realloc` stays alive until the program
passes the same allocation to `free`.

That power comes with bookkeeping. A function that allocates memory should make
ownership clear, handle allocation failure, and define exactly who must call
`free`.

# Examples

```c
#include <stdlib.h>
#include <string.h>

char *clone_label(const char *label) {
    size_t length = strlen(label);
    char *copy = malloc(length + 1);

    if (copy == NULL) {
        return NULL;
    }

    memcpy(copy, label, length + 1);
    return copy;
}

int main(void) {
    char *label = clone_label("forge");
    if (label == NULL) {
        return 1;
    }

    free(label);
    return 0;
}
```

# Quiz

1. Why does `clone_label` allocate `length + 1` bytes?
2. Who owns the pointer returned from `clone_label`?
3. What should the caller do when `clone_label` returns `NULL`?
4. What bug appears if the caller forgets `free(label)`?

# Summary

Heap allocation is a contract. The allocating function must document ownership,
the caller must release the allocation, and every error path must leave memory in
a known state.
