# Architecture Decisions

## ADR 0001: Editor Independence

Forge observes workspaces and explains compiler/test feedback, but it does not
replace the learner's editor. This preserves real developer workflows and keeps
the desktop shell focused on learning feedback.

## ADR 0002: Rust Crate Boundaries

Backend crates map to product responsibilities:

- `forge-core` owns shared domain contracts.
- `forge-watcher` will watch files and publish file events.
- `forge-runner` will run compilers, tests, and formatters.
- `forge-content` will index lessons, exercises, and projects.
- `forge-progress` will track completion and mastery state.
- `forge-analytics` will compute local learning metrics.
- `forge-ai` will abstract cloud and local mentor providers.

## ADR 0003: Tauri Shell Outside Workspace

The Tauri app is a separate Rust package under `apps/desktop/src-tauri`. Keeping
it outside the root Rust workspace lets backend crates compile and test without
desktop framework dependencies.

## ADR 0004: WebSocket Contract First

Forge will need live updates from workspace watching, runners, progress, content
indexing, and AI mentor flows. Phase 1 defines shared event types in Rust and
TypeScript before adding the transport layer.

## ADR 0005: Flat Live Event Envelope

WebSocket messages use `{ "type": "...", "payload": { ... } }`. The flat event
type keeps the frontend subscription model simple while Rust keeps richer domain
enums internally.

## ADR 0006: Runner Planning Before Workflow Automation

Runner support starts with command planning and a process-runner trait. Forge can
now decide which command belongs to C or Rust actions without prematurely adding
exercise validation, UI workflows, or long-running job orchestration.

## ADR 0007: Database Crate Owns SQLite

SQLite access lives in `forge-database`, separate from product services. The
crate owns connection setup, migration application, and repository APIs for the
initial schema. Repositories accept caller-supplied IDs so services can decide
whether identity is deterministic, imported, or generated later.

## ADR 0008: Local User Placeholder

Phase 3 persists data under a stable `local-user` account. This makes workspaces
and progress durable without adding authentication or instructor account flows
before the product needs them.

## ADR 0009: Desktop Workbench Frontend

The Phase 4 Vue surface is a dense desktop workbench with a navigation rail,
dashboard, workspace panel, settings panel, and live event trace. It deliberately
does not include a code editor. The frontend sends workspace paths to the backend
and listens for backend events, preserving Forge's editor-independent product
pillar. Workspace file interaction is read-only: Forge can list files and
preview text, but source edits stay in the learner's chosen editor.

## ADR 0010: Browser-Compatible Backend API

The backend applies permissive CORS in development so the Vite frontend can call
`127.0.0.1:4848` from `127.0.0.1:5173`. Production packaging can narrow this once
the Tauri shell owns the final origin and security model.

## ADR 0011: Content Crate Owns Lesson Parsing

Lesson parsing lives in `forge-content`, not in the web app or database crate.
The parser reads local Markdown with frontmatter, validates required sections,
extracts quiz questions, and returns structured lesson data. This keeps content
portable across CLI, desktop, and future instructor workflows.

## ADR 0012: Markdown-Lite Rendering First

The Phase 5 frontend renders the lesson structures with a small Markdown-lite
block renderer for paragraphs, numbered lists, and fenced code. This is enough
for the current content contract and avoids committing to a full Markdown
rendering stack before quizzes, diagrams, and checkpoints are designed.

## ADR 0013: Exercise Validation Uses Existing Workspaces

Phase 6 validates exercises by running test commands in a user-supplied
workspace path. Forge does not create an editor or own the source files. The
validation endpoint emits runner events and returns command output so the UI can
teach from real compiler/test feedback.

## ADR 0014: Runner Cycle Deferred

The current backend server lives in `forge-core`, while `forge-runner` depends on
`forge-core` for shared event types. To avoid a circular dependency in Phase 6,
the validation endpoint keeps a small local language-to-test-command planner. A
future backend application crate should own server wiring and call
`forge-runner` directly.

## ADR 0015: Guided Projects Are Structured Content

Phase 7 treats guided projects as structured Markdown content with overview,
milestones, acceptance tests, and stretch goals. Milestones are persisted in
SQLite for future progress tracking, while the source Markdown remains the
authoritative editable content artifact.

## ADR 0016: Acceptance Tests Run Outside Forge

Project acceptance tests run commands in the learner's existing workspace rather
than inside an embedded editor or generated project sandbox. This keeps Forge
editor-independent and lets learners build with normal C/Rust project tooling.

## ADR 0017: AI Mentor Provider Boundary First

Phase 8 introduces `forge-ai` as the provider abstraction for tutor, reviewer,
debugger, and architect mentor modes. The backend currently uses a deterministic
mock provider so the API contract, frontend workflow, live events, and lesson
recommendations can be tested without credentials, network access, or sending
workspace context to a third party.

The supported provider enum already names cloud and local targets: OpenAI,
Anthropic, OpenRouter, Ollama, LM Studio, and Mock. Real provider clients should
be added behind the same trait with explicit configuration and privacy controls.

## ADR 0018: Analytics From Local Progress First

Phase 9 computes analytics from indexed content and the local `progress` table
instead of introducing event-sourced attempt history or remote reporting. This
keeps the report deterministic, private, and available offline while the product
is still proving its learning loops.

Successful exercise validation marks the exercise complete, and successful
project acceptance marks that project's milestones complete. The analytics crate
then derives completion rate, exercise pass rate, project completion, language
mastery, and recommendations from those rows. Future phases can add attempt
history, timing, and richer trend reporting without changing Forge's
editor-independent boundary.

## ADR 0019: Tauri-First Release Packaging

Phase 10 standardizes on Tauri for desktop bundle and installer generation. The
Vue frontend is built into `apps/web/dist`, and Tauri bundles that output along
with local content and database migration resources.

The release workflow is manual and artifact-oriented for now. It builds on
macOS, Windows, and Linux, uploads candidate bundles, and leaves signing,
notarization, updater feeds, and public publishing as explicit follow-up work.
This keeps release automation useful without implying that unsigned development
artifacts are production distribution artifacts.

## ADR 0020: Local AI Provider Connections Are User Configured

Forge lets learners configure Ollama and LM Studio connections with a provider,
base URL, optional model, and friendly name. The URL may point to the host
machine, such as `127.0.0.1`, or another reachable machine on the learner's
network.

The frontend stores these connection records locally and sends the selected
connection with mentor requests. The backend validates that only Ollama and LM
Studio use this local-provider connection shape, and it rejects cloud providers
until credential and privacy controls exist. Ollama and LM Studio HTTP calls run
behind the existing `forge-ai` provider trait with bounded request timeouts and
normalized mentor responses.

## ADR 0021: CLI Parity and Editor Bridge

Forge should grow a first-class CLI that can perform every workflow exposed by
the UI: workspace opening, content browsing, exercise validation, project
acceptance, AI mentor requests, analytics, and live trace streaming. The CLI
should use the same backend APIs and persistence model as the desktop app so
terminal and UI workflows remain consistent.

Forge remains editor-independent, but editor independence does not prevent
explicit editor integrations. A future editor bridge may provide adapters for
Neovim, VS Code, and Zed that insert Forge-generated lines into the user's
active editor buffer. Examples include comments, TODO follow-ups, compiler
explanations, review notes, and lesson links.

Editor insertion must be user-initiated, auditable, and undo-friendly. The
bridge should not silently rewrite files, and Forge should still avoid embedding
or replacing a source editor in the desktop UI.
