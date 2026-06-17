---
id: line-indexer
title: Line Indexer
language: mixed
difficulty: intermediate
tags:
  - files
  - cli
  - parsing
  - testing
---

# Overview

Build a command-line tool that reads a text file and prints line numbers for
lines matching a query. The project can be implemented in C or Rust, but it
should use normal filesystem APIs, return clear errors, and include tests around
empty files, missing files, and repeated matches.

# Milestones

1. Accept a file path and query string from command-line arguments.
2. Read the file contents and report a useful error when the file cannot be read.
3. Print one-based line numbers and matching line text.
4. Make matching case-sensitive first, then add a documented case-insensitive option.
5. Add tests for no matches, multiple matches, empty input, and missing files.

# Acceptance Tests

1. Searching a file with two matching lines prints both one-based line numbers.
2. Searching with no matches exits successfully and prints no match rows.
3. Missing files produce a non-zero exit code and a clear error message.
4. The case-insensitive option matches different capitalization.

# Stretch Goals

1. Add context lines before and after each match.
2. Support reading from standard input when the path is `-`.
3. Compare the Rust and C implementations in a short design note.
4. Emit JSON output for use by another tool.
