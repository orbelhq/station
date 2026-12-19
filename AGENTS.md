# AGENTS.md — Orbel Station

Orbel Station is the desktop app that runs Orbel projects locally with no PHP, Composer or Docker to install.
It is a Tauri 2 app: a Rust engine and a Svelte interface.

## Commands

- Install: `npm --prefix app ci`
- Run: `npm --prefix app run tauri dev`
- Verify: `cargo xtask check` (interface build and type check, rustfmt, clippy, tests). A task is finished only when it passes.

## Layout

The app is three layers, and a call always goes down them in this order:
`app/src` (Svelte) → `api.ts` → Tauri command in `app/src-tauri/src/commands.rs` → `Station` in `station-core`.

| Path | Role |
| --- | --- |
| `crates/station-core/src/station.rs` | `Station`: the projects and their running servers, the entry point of the app |
| `crates/station-core/src/registry.rs` | `Registry`: the list of projects in `projects.json` (add, remove, PHP version, engine) |
| `crates/station-core/src/project.rs` | `Project` and `Engine` (Native or Capsule): URL, `.test` domain, `vendor/` and `compose.yaml` checks |
| `crates/station-core/src/language.rs` | `Language` and `LANGUAGES`: per language, its manifest, framework package and versions |
| `crates/station-core/src/runtime.rs` | `Runtime`: downloads FrankenPHP and Composer for one PHP version |
| `crates/station-core/src/server.rs` | `Server`: one running FrankenPHP or `docker compose` process and its logs |
| `crates/station-core/src/domains.rs` | `Domains`: the `.test` proxy, its Caddyfile, the local authority and the hosts file block |
| `crates/station-core/src/admin.rs` | The steps the person approves: administrator scripts, and on macOS the trust of the local authority |
| `crates/station-core/src/logs.rs` | `Logs`: the last lines of a process, made readable |
| `crates/station-core/src/home.rs` | `Home`: the paths under `~/.orbel/station` |
| `crates/station-core/src/process.rs` | Background commands (no console window on Windows) |
| `crates/station-core/src/error.rs` | `Error`: every failure, written for the person who reads it in the app |
| `crates/station-core/tests` | Integration tests, one file per type |
| `app/src-tauri/src/main.rs` | Builds the app, registers the commands, stops the projects on quit |
| `app/src-tauri/src/commands.rs` | One Tauri command per action, each a thin call to `Station` |
| `app/src-tauri/src/tray.rs`, `updates.rs` | The menu bar icon; the update check at start |
| `app/src/App.svelte`, `api.ts`, `app.css` | The window, one function per command, the design tokens |
| `xtask` | `cargo xtask check` |
| `.github/workflows/runtimes.yml` | Builds the PHP runtimes (version × system) into the `runtimes-v1` release |

## Add an action to the app

1. Write the behaviour in `station-core` (usually a method of `Station`) with a test in `crates/station-core/tests`.
2. Add a command in `commands.rs` that calls it, and register it in `generate_handler!` in `main.rs`.
3. Add the matching function in `api.ts`, then use it in `App.svelte`.

## Support a PHP version or an extension

- A PHP version: add it to the `versions` of `PHP` in `language.rs` and to both matrices of `runtimes.yml`, then run the
  `Runtimes` workflow so that its assets exist before the release.
- An extension: add it to `PHP_EXTENSIONS` (Linux, macOS) and to the Windows `php.ini` list in `runtimes.yml`.

Update this layout when a file is added, moved or changes role.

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
