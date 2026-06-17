# FORGE - ARCHITECTURE

## Overview

Forge consists of:

- Rust Backend
- Vue 3 Frontend
- Tauri Desktop Shell
- Forge CLI
- Editor Bridge Adapters
- SQLite Database
- WebSocket Event System

Repository:

forge/

apps/
  desktop/
  web/

crates/
  core/
  watcher/
  runner/
  content/
  progress/
  analytics/
  ai/

## Core Principle

Users write code in any editor.

Forge watches the workspace and provides:
- Compiler feedback
- Runtime output
- Test results
- Learning guidance

## CLI and Editor Bridge Direction

The future Forge CLI should expose the same product workflows as the UI:
workspace management, content browsing, validation, project acceptance, AI
mentor requests, analytics, and live trace streaming.

Editor bridge adapters should be separate from the core backend. They may insert
Forge-generated lines into Neovim, VS Code, and Zed buffers when explicitly
requested by the user. Forge still should not embed or replace an editor.
