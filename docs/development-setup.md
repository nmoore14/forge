# Development Setup

## Prerequisites

- Rust stable and Cargo.
- Node.js 20 or newer.
- npm.
- Tauri system prerequisites for your operating system.
- C and Rust toolchains for future runner work:
  - `clang` or `gcc` for C.
  - `cargo` and `rustc` for Rust.

## First-Time Setup

From the repository root:

```sh
cargo test --workspace
```

Install frontend dependencies:

```sh
npm install
```

## Common Commands

Run the placeholder backend:

```sh
cargo run -p forge-core --bin forge-backend
```

Start the backend server:

```sh
cargo run -p forge-core --bin forge-backend -- serve 127.0.0.1:4848 forge.db
```

Try the Phase 8 mock AI mentor endpoint:

```sh
curl -s -X POST http://127.0.0.1:4848/api/ai/mentor \
  -H 'content-type: application/json' \
  -d '{"mode":"debugger","prompt":"borrow of moved value","provider":"mock"}'
```

Try a configured Ollama connection. This contacts the configured Ollama server:

```sh
curl -s -X POST http://127.0.0.1:4848/api/ai/mentor \
  -H 'content-type: application/json' \
  -d '{"mode":"tutor","prompt":"explain ownership","connection":{"name":"Ollama LAN","provider":"ollama","base_url":"http://127.0.0.1:11434","model":"llama3.1"}}'
```

For LM Studio on the host machine, use `http://127.0.0.1:1234`. For another
machine, replace the host with its reachable address, such as
`http://192.168.1.20:1234`.

Try the Phase 9 analytics report endpoint:

```sh
curl -s http://127.0.0.1:4848/api/analytics/report
```

Run the Phase 11 CLI against the local backend:

```sh
cargo run -p forge-cli --bin forge -- health
cargo run -p forge-cli --bin forge -- content lessons
cargo run -p forge-cli --bin forge -- analytics report
```

Run the AI mentor from the CLI:

```sh
cargo run -p forge-cli --bin forge -- ai mentor reviewer "Review this workspace" --workspace /path/to/workspace
```

Watch a workspace and produce a new mentor response after file save events:

```sh
cargo run -p forge-cli --bin forge -- ai mentor reviewer --workspace /path/to/workspace --watch
```

Use JSON output for scripts:

```sh
cargo run -p forge-cli --bin forge -- --format json content exercises
```

Point the CLI at a non-default backend with either `--backend <url>` or the
`FORGE_BACKEND_URL` environment variable.

Open a workspace from the CLI:

```sh
cargo run -p forge-core --bin forge-backend -- open-workspace /path/to/workspace
```

Open and persist a workspace:

```sh
cargo run -p forge-core --bin forge-backend -- open-workspace /path/to/workspace forge.db
```

List and preview workspace files through the backend:

```sh
curl -s -X POST http://127.0.0.1:4848/api/workspaces/files \
  -H 'content-type: application/json' \
  -d '{"root_path":"/path/to/workspace"}'

curl -s -X POST http://127.0.0.1:4848/api/workspaces/files/read \
  -H 'content-type: application/json' \
  -d '{"root_path":"/path/to/workspace","path":"src/main.rs"}'
```

File preview is read-only and limited to UTF-8 text files under 512 KiB.

Run database migrations:

```sh
cargo run -p forge-core --bin forge-backend -- migrate-db forge.db
```

Index lesson, exercise, and project content:

```sh
cargo run -p forge-core --bin forge-backend -- index-content forge.db content/lessons content/exercises content/projects
```

Run the web frontend:

```sh
npm run web:dev
```

The web app defaults to `http://127.0.0.1:4848` for backend requests and
`ws://127.0.0.1:4848/ws/events` for live events. Change the backend URL from the
Settings view when using a different port.

Run the Tauri desktop shell:

```sh
npm run desktop:dev
```

Build the web frontend:

```sh
npm run web:build
```

Build the Tauri desktop bundle:

```sh
npm run desktop:build
```

Run the local release gate:

```sh
npm run release:check
```

## Phase Boundaries

Phase 11 adds the user-facing `forge` CLI for workspace, content, validation,
project acceptance, playground, AI mentor, analytics, and trace workflows. It
uses the same local backend as the web and desktop UI and supports human output
plus JSON output for scripts.

Phase 12 starts the editor bridge in the CLI. Neovim is the first adapter:
`forge editor neovim insert` previews Forge-generated guidance by default and
can apply at the active Neovim cursor only when `--apply` is provided. Zed is
next, followed by VS Code.

Signing, notarization, automatic updates, and public publishing remain out of
scope.

Do not add embedded source-editing surfaces, GraphQL, or React.

Future editor bridge work is allowed only through explicit adapter boundaries
for editors such as Neovim, VS Code, and Zed. Those adapters should insert
Forge-generated lines only after user intent is clear, and they should preserve
the user's normal editor undo/review workflow.
