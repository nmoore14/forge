# Release Guide

Forge releases are desktop-first Tauri builds backed by the Rust workspace and
the Vue frontend. Phase 10 establishes the release path; signing, notarization,
and public update feeds are still explicit future work.

## Release Checklist

1. Update versions in `package.json`, `apps/web/package.json`,
   `apps/desktop/package.json`, `Cargo.toml`, and
   `apps/desktop/src-tauri/tauri.conf.json`.
2. Regenerate desktop icons when the brand mark changes:

   ```sh
   npm run icons:generate
   ```

3. Run the local release gate:

   ```sh
   npm run release:check
   ```

4. Inspect Tauri artifacts under `apps/desktop/src-tauri/target/release/bundle`.
5. Smoke test the built desktop app with a real C or Rust workspace.
6. Tag the release after artifacts are verified.

## Packaging Decisions

- Tauri owns the desktop shell and installer generation.
- The Vue app is built into `apps/web/dist` and bundled by Tauri.
- Lesson, exercise, project, and migration files are included as Tauri bundle
  resources.
- Forge keeps the backend local-first. The current release foundation expects
  the backend service to run locally on `127.0.0.1:4848`; a later release pass
  should decide whether Tauri supervises that service or embeds it directly.
- The content security policy only allows the app to connect to the local Forge
  HTTP/WebSocket backend.

## Installer Workflow

Use the manual GitHub Actions workflow in `.github/workflows/release.yml` to
build candidate artifacts on macOS, Windows, and Linux. The workflow uploads
artifacts for inspection but does not publish them automatically.

Before public distribution, add:

- macOS Developer ID signing and notarization.
- Windows code signing.
- Linux package metadata review.
- A signed updater feed if automatic updates are enabled.
