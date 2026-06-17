# FORGE ARCHITECTURE

## System Overview

Frontend (Vue)
    ↓
WebSocket/API
    ↓
Backend (Rust)
    ↓
SQLite

CLI (Rust)
    ↓
Shared API/client boundary
    ↓
Backend (Rust)

Editor adapters (Neovim, VS Code, Zed)
    ↓
Forge CLI/editor bridge protocol
    ↓
Backend (Rust)

## Backend Services

### Workspace Service
- Open workspace
- Persist workspace
- Detect language

### Watcher Service
- notify crate
- debounce events
- workspace indexing

### Runner Service
- gcc
- clang
- cargo
- rustc
- make

### Content Service
- Markdown parsing
- Search
- Lesson indexing

### Progress Service
- Completion tracking
- Mastery tracking

### AI Service
Provider abstraction:
- OpenAI
- Anthropic
- OpenRouter
- Ollama
- LM Studio

## Frontend

### Layouts
- Dashboard
- Learn
- Practice
- Build
- Settings

### Stores
- workspace
- lessons
- exercises
- projects
- ai
- progress

## CLI

The Forge CLI should provide terminal access to the same workflows as the UI:

- `forge workspace open`
- `forge workspace files`
- `forge learn list`
- `forge learn show`
- `forge practice list`
- `forge practice validate`
- `forge build list`
- `forge build accept`
- `forge ai ask`
- `forge analytics report`
- `forge trace`

The CLI should support human-readable output by default and structured JSON for
tooling. It should use the same backend APIs, content loaders, provider
configuration, and SQLite persistence model as the desktop app.

## Editor Bridge

Editor bridge adapters allow Forge to place guidance directly into the user's
active editor without embedding an editor in Forge.

Initial adapters:
- Neovim
- VS Code
- Zed

Supported insertion targets:
- current cursor line
- selected range
- file-level header or footer comment
- new scratch buffer or side document

Supported inserted content:
- hints
- TODO follow-ups
- compiler explanations
- code review notes
- lesson links
- acceptance-test notes

All editor insertions should be explicit user actions. The bridge should expose
a preview/diff where possible, preserve undo behavior in the target editor, and
avoid silently modifying files.

## Database

### users
### lessons
### exercises
### projects
### milestones
### progress
### ai_sessions

## Plugin Architecture

LanguagePlugin

Methods:
- compile()
- run()
- test()
- explainError()

Initial plugins:
- C
- Rust

Future:
- Zig
- Go
- Odin
- C++
