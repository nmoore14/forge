# FORGE - PRODUCT SPECIFICATION

## Vision
Forge is a desktop-first, editor-independent learning platform for systems programming.

**Tagline:** Learn. Practice. Build.

Forge teaches C and Rust through real-world development workflows while allowing developers to use any editor they choose.

### Core Areas
- Learn
- Practice
- Build
- Playground
- AI Mentor
- Progress Tracking
- Forge CLI
- Editor Bridge

Forge is not an IDE. Forge is a learning companion that watches workspaces and provides live educational feedback.

## Future CLI and Editor Bridge

Forge should eventually provide a first-class CLI that can do everything the UI
can do: open workspaces, list content, run validation, request AI mentor help,
show progress, and stream live trace events.

The CLI should also support editor adapters for Neovim, VS Code, and Zed. These
adapters may insert Forge-generated lines into the user's active editor buffer,
such as comments, hints, TODO follow-ups, test notes, or explanation snippets.
This preserves editor independence while letting Forge place guidance directly
where the learner is working.
