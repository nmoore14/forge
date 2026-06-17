---
id: c-ring-buffer
title: C Ring Buffer
language: c
difficulty: advanced
tags:
  - c
  - data-structures
  - memory
  - testing
---

# Overview

Build a fixed-capacity ring buffer for bytes. The implementation should expose a
small API for initialization, push, pop, length, and capacity while preserving
the invariant that unread bytes are never overwritten unless the caller
explicitly chooses that behavior.

# Milestones

1. Define a `RingBuffer` struct with storage, capacity, head, tail, and length fields.
2. Implement initialization for caller-owned storage.
3. Implement `ring_push` and reject writes when the buffer is full.
4. Implement `ring_pop` and reject reads when the buffer is empty.
5. Add tests for wraparound, full buffers, empty buffers, and single-element buffers.

# Acceptance Tests

1. Pushing then popping one byte returns the same byte.
2. Pushing past capacity fails without changing existing unread data.
3. Popping from an empty buffer fails without writing to the output pointer.
4. Wraparound preserves FIFO ordering after several push and pop operations.

# Stretch Goals

1. Add a bulk write API that returns the number of bytes accepted.
2. Add a bulk read API that drains up to the requested number of bytes.
3. Add an overwrite mode and document how it changes the invariant.
4. Port the data structure to Rust and compare the ownership model.
