# AGENTS.md — Orbel Station

Orbel Station is the desktop app that runs Orbel projects locally with no PHP, Composer or Docker to install.
It is a Tauri 2 app: a Rust engine and a Svelte interface.

## Commands

- Install: `npm --prefix app ci`
- Run: `npm --prefix app run tauri dev`
- Verify: `cargo xtask check` (interface build and type check, rustfmt, clippy, tests). A task is finished only when it passes.

## Layout

| Folder | Content |
| --- | --- |
| `crates/station-core/src` | `Language` (the `LANGUAGES` table), `Runtime` (FrankenPHP and Composer download), `Registry` (projects.json), `Server` (one FrankenPHP process), `Station` (projects and their servers) |
| `crates/station-core/tests` | Integration tests, one file per type |
| `app/src-tauri/src` | `main.rs` builds the app; `commands.rs` holds one Tauri command per action; `tray.rs` the menu bar icon |
| `app/src` | `App.svelte` (the window), `api.ts` (one function per command), `app.css` (design tokens) |

## Rules

- All logic lives in `station-core`; the app only turns errors into text and calls the engine.
- Slow work (downloads, Composer) runs in `async` commands, outside the `Station` lock.
- clippy pedantic with `-D warnings`; no `unwrap`, `expect` or `panic` outside tests; no `unsafe`.
- Functions ≤ 30 lines, files ≤ 300 lines, ≤ 4 parameters, nesting ≤ 3, lines ≤ 120 characters.
- Every behaviour change in `station-core` has a test.
- A new language (Go, Rust...) is one entry in `LANGUAGES` (`language.rs`), plus its runtime and server, added
  when its Orbel skeleton is published; nothing else names a language.
- Interface: Orbel design tokens from `app.css` only (Sora, JetBrains Mono, ink, cream, flare, ion), no shadow, no gradient.
- Keep it small: no feature, option or dependency that nobody uses yet.
- Code, comments and messages in English. Commits follow Conventional Commits.
- A pull request holds exactly one commit; it targets the default branch `0.x`.
