# Forge

Forge is a desktop-first learning companion for C and Rust. It is not an IDE:
learners keep writing code in their own editor while Forge watches a workspace,
runs compilers and tests, and presents live educational feedback.

This repository currently implements Phase 10 of the foundation:

- Rust workspace with clean crate boundaries.
- Vue 3 + TypeScript web frontend.
- Tauri desktop shell.
- SQLite initial migration.
- Shared live-event type definitions.
- Eight example lessons, eight exercises, and four guided projects spanning
  beginner and intermediate C/Rust workflows.
- Editor-independent workspace opening, language detection, read-only file
  browsing, and text-file preview.
- File watcher event normalization and debouncing.
- Runner command planning and process execution boundary.
- In-process event bus and WebSocket event endpoint.
- SQLite migration runner and repository layer.
- Vue desktop layout system with Dashboard, Workspace, Learn, Practice, Build,
  Playground, AI Mentor, Analytics, and Settings views.
- Frontend backend-health checks, workspace opening, and WebSocket event feed.
- Lesson Markdown/frontmatter loading, validation, indexing, and backend APIs.
- Learn module lesson list/detail rendering with quiz checkpoints.
- Exercise Markdown/frontmatter loading, validation, indexing, and backend APIs.
- Practice module exercise rendering with starter files, tests, hints, and a
  workspace test-run validation flow.
- Guided project Markdown/frontmatter loading, milestone indexing, project APIs,
  and Build module rendering.
- Project acceptance-test flow against an existing workspace.
- Playground module for compiler exploration: runs compile/run/test/format
  toolchain commands against the learner's own workspace and reports live output,
  status, and a recent-run history without ever editing source files.
- AI mentor provider boundary with deterministic mock responses for local
  development and tests, plus Ollama and LM Studio local-provider calls.
- AI mentor backend endpoint, live AI events, and Vue AI Mentor workbench view.
- User-configurable Ollama and LM Studio connections for providers running on
  the host machine or another reachable machine.
- Local-first analytics report with completion, exercise pass, project
  milestone, language mastery, and recommendation metrics.
- Successful exercise and project validation flows update local progress for
  analytics.
- Tauri release packaging metadata, bundle resources, desktop icons, release
  checklist, and manual multi-platform release workflow.

## Repository Layout

```text
forge/
  apps/
    desktop/        Tauri desktop shell
    web/            Vue 3 + TypeScript frontend
  crates/
    core/           Shared domain contracts and backend entrypoint
    watcher/        Workspace file-watching boundary
    runner/         Compiler, test, and formatter runner boundary
    content/        Lesson, exercise, and project content boundary
    progress/       Completion and mastery tracking boundary
    analytics/      Local learning metrics boundary
    ai/             AI mentor provider boundary
    database/       SQLite connection, migrations, and repositories
  content/
    lessons/        Markdown lesson content
    exercises/      Markdown exercise content
    projects/       Guided project content
  database/
    migrations/     SQLite migrations
  docs/             Development and architecture notes
```

## Planned CLI and Editor Bridge

Forge should eventually include a first-class CLI with parity for the desktop UI
workflows: workspace management, content browsing, validation, project
acceptance, AI mentor requests, analytics, and live trace streaming.

The CLI is also the planned home for editor bridge integrations. Adapters for
Neovim, VS Code, and Zed may insert Forge-generated lines into the user's active
editor buffer, such as hints, TODO follow-ups, compiler explanations, review
notes, and lesson links. Insertions should be explicit, previewable where
possible, and undo-friendly. Forge still does not embed or replace an editor.

## Run the Backend

Print backend readiness:

```sh
cargo run -p forge-core --bin forge-backend
```

Start the HTTP and WebSocket backend:

```sh
cargo run -p forge-core --bin forge-backend -- serve 127.0.0.1:4848 forge.db
```

The backend indexes `content/lessons`, `content/exercises`, and
`content/projects` on startup. You can also index content manually:

```sh
cargo run -p forge-core --bin forge-backend -- index-content forge.db content/lessons content/exercises content/projects
```

Open and inspect a workspace without starting the server:

```sh
cargo run -p forge-core --bin forge-backend -- open-workspace /path/to/workspace
```

Open and persist a workspace:

```sh
cargo run -p forge-core --bin forge-backend -- open-workspace /path/to/workspace forge.db
```

Run SQLite migrations:

```sh
cargo run -p forge-core --bin forge-backend -- migrate-db forge.db
```

Run backend crate tests with:

```sh
cargo test --workspace
```

Backend endpoints:

- `GET /health`
- `POST /api/workspaces/open` with JSON body `{ "path": "/path/to/workspace" }`
- `POST /api/workspaces/files` with JSON body `{ "root_path": "/path/to/workspace" }`
- `POST /api/workspaces/files/read` with JSON body `{ "root_path": "/path/to/workspace", "path": "relative/file.c" }`
- `GET /api/lessons`
- `GET /api/lessons/:id`
- `GET /api/exercises`
- `GET /api/exercises/:id`
- `POST /api/exercises/:id/validate`
- `GET /api/projects`
- `GET /api/projects/:id`
- `POST /api/projects/:id/acceptance`
- `GET /api/playground/capabilities`
- `POST /api/playground/run`
- `POST /api/ai/mentor`
- `GET /api/analytics/report`
- `GET /ws/events`

## Run the Frontend

Install web dependencies, then start Vite:

```sh
npm install
npm run web:dev
```

The frontend runs at `http://127.0.0.1:5173`.

The frontend expects the backend at `http://127.0.0.1:4848` by default.
You can change that URL in Settings.

## Run the Desktop Shell

Install dependencies for both apps, then start Tauri:

```sh
npm install
npm run desktop:dev
```

The Tauri shell launches the Vue frontend and exposes a minimal backend status
command. Real cloud/local AI provider calls, signing/notarization, and automatic
updates remain intentionally out of scope for Phase 10.

Build a production desktop bundle:

```sh
npm run desktop:build
```

Run the local release gate:

```sh
npm run release:check
```

See [docs/release.md](/Users/nickmoore/Desktop/dev/projects/forge/docs/release.md) for packaging
steps and installer workflow notes.

## Major Decisions

- Forge remains editor-independent and does not include a code editor.
- Future CLI/editor bridge support may insert guidance into Neovim, VS Code,
  and Zed by explicit user request, while preserving editor independence.
- Rust backend crates are split by product responsibility instead of UI route.
- Tauri is kept outside the Rust workspace so core backend crates can be tested
  without desktop dependencies.
- Event definitions exist in Rust and TypeScript and use a flat `{ type, payload }`
  WebSocket envelope.
- SQLite persistence is isolated in `forge-database`; the repository layer uses
  caller-supplied IDs so product services stay in control of domain identity.
- The frontend is a desktop workbench, not a code editor. It accepts workspace
  paths and displays backend signals, but never embeds an editing surface.
- The Learn module renders structured lesson content from local Markdown files;
  richer Markdown features can be added behind the content crate later.
- The Practice module renders structured exercise content from local Markdown
  files and validates against the learner's own workspace via backend test
  commands.
- The Build module renders guided projects from local Markdown files and runs
  acceptance-test commands in the learner's own workspace.
- The Playground module reuses the runner command matrix to execute
  compile/run/test/format commands in the learner's own workspace. It stays
  editor-independent: Forge runs toolchain commands and surfaces their output but
  never creates or edits scratch files for the learner.
- The AI Mentor module uses a provider abstraction and a deterministic mock
  provider first, so the UI, API, events, and lesson recommendations can mature
  before Forge sends prompts to cloud or local model providers.
- Ollama and LM Studio connections are stored locally in the frontend and sent
  to the backend with mentor requests. The backend validates local-provider
  connection shape, calls the configured local model server, and normalizes model
  output into Forge's mentor response shape. Cloud providers remain blocked until
  credential and privacy controls exist.
- Analytics are computed from local indexed content and progress rows. The
  report is deliberately deterministic and local-first; richer timing,
  historical attempt, and cohort reporting can build on this later.
- Release packaging is Tauri-first. The web app, content files, and database
  migrations are bundled as desktop resources, while signing/notarization and
  automatic updates remain explicit future release tasks.
