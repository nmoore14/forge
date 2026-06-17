---
id: cli-task-tracker
title: CLI Task Tracker
language: mixed
difficulty: beginner
tags:
  - cli
  - files
  - testing
---

# Overview

Build a small command-line task tracker that stores tasks in a local file and
supports adding, listing, completing, and deleting tasks.

# Milestones

1. Parse a command and arguments.
2. Persist tasks to a plain text or JSON file.
3. List tasks with completion status.
4. Mark a task complete.
5. Add acceptance tests for the command behavior.

# Acceptance Tests

1. Adding a task writes it to the data file.
2. Listing tasks shows pending and completed tasks.
3. Completing a task changes its status without deleting it.
4. Invalid commands return a helpful error.

# Stretch Goals

1. Add due dates.
2. Add filtering by completion state.
3. Port the implementation between C and Rust and compare tradeoffs.

