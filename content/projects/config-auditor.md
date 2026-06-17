---
id: config-auditor
title: Config Auditor
language: rust
difficulty: intermediate
tags:
  - cli
  - parsing
  - errors
  - testing
---

# Overview

Build a command-line tool that reads a simple `key=value` configuration file and
reports duplicate keys, empty keys, missing separators, and required settings.
The project should keep parsing separate from file I/O so the parser can be
tested without touching the filesystem.

# Milestones

1. Accept a config file path from command-line arguments.
2. Parse non-empty, non-comment lines into key/value pairs.
3. Report line numbers for malformed lines and duplicate keys.
4. Validate that required keys such as `host`, `port`, and `mode` are present.
5. Add tests for parser success, malformed lines, duplicate keys, and missing required keys.

# Acceptance Tests

1. A valid config file exits successfully and prints a summary of parsed keys.
2. A line without `=` exits with a non-zero status and reports its line number.
3. Duplicate keys are rejected with both the original and duplicate line numbers.
4. Missing required keys produce a clear validation error.

# Stretch Goals

1. Support quoted values without stripping spaces inside the quotes.
2. Add a `--json` flag for machine-readable diagnostics.
3. Add suggestions for common misspelled keys.
4. Split the parser into a reusable library crate.
