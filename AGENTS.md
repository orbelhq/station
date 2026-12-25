# AGENTS.md — Orbel Station

Orbel Station is the desktop app that runs Orbel projects locally: those in PHP with nothing else to install, those in
Go, Node.js, Rust and Kotlin with the tools of the computer.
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
| `crates/station-core/src/station.rs` | `Station`: the projects, their servers and status, the PHP runtimes list, the settings; the entry point |
| `crates/station-core/src/registry.rs` | `Registry`: the list of projects in `projects.json` (add, remove, PHP version, engine) |
| `crates/station-core/src/project.rs` | `Project` and `Engine` (Native or Capsule): URL, `.test` domain, dependencies and `compose.yaml` checks |
| `crates/station-core/src/language.rs` | `Language` and `LANGUAGES`: per language, its manifest, its framework package, and the versions of the app or the tools of the computer that run it |
| `crates/station-core/src/setup.rs` | What comes before a server starts, in any language: runtime or tools, creation, dependencies |
| `crates/station-core/src/cli.rs` | `Cli`: the `orbel` command, downloaded once, that creates and serves the projects that run on the tools of the computer |
| `crates/station-core/src/runtime.rs` | `Runtime`: installs, removes and reads the exact version of FrankenPHP and Composer for one PHP version |
| `crates/station-core/src/composer.rs` | Composer run with the PHP of a `Runtime`: creates a PHP project, installs its dependencies |
| `crates/station-core/src/download.rs` | Downloads with progress and cancel (`Progress`), and the Windows zip |
| `crates/station-core/src/tools.rs` | `TOOLS`: Go, Node.js, Rust, Java, Git and Docker, found in the `PATH` and their usual folders, with their version |
| `crates/station-core/src/shell.rs` | The `PATH` of the person's terminal, which an app started from the Dock does not have |
| `crates/station-core/src/settings.rs` | `Settings`: the choices of the Settings window, in `settings.json` |
| `crates/station-core/src/saved.rs` | `save`: writes a JSON file whole or not at all |
| `crates/station-core/src/desktop.rs` | Opens a project in a code editor or a terminal |
| `crates/station-core/src/server.rs` | `Server`: one running FrankenPHP, `orbel serve` or `docker compose` process and its logs |
| `crates/station-core/src/domains.rs` | `Domains`: the `.test` proxy, its Caddyfile and its setup |
| `crates/station-core/src/authority.rs` | `Authority`: the local certificate authority, limited to web servers under `.test` |
| `crates/station-core/src/hosts.rs` | The hosts file: reads it and writes the block of Orbel Station |
| `crates/station-core/src/admin.rs` | The steps the person approves: administrator scripts, and on macOS the trust of the local authority |
| `crates/station-core/src/logs.rs` | `Logs`: the last lines of a process, each with its time and level |
| `crates/station-core/src/home.rs` | `Home`: the paths under `~/.orbel/station` |
| `crates/station-core/src/process.rs` | Background commands (no console window on Windows), and the end of a server with the processes under it |
| `crates/station-core/src/error.rs` | `Error`: every failure, written for the person who reads it in the app |
| `crates/station-core/tests` | Integration tests, one file per type |
| `app/src-tauri/src/main.rs` | Builds the app, registers the commands, stops the projects on quit |
| `app/src-tauri/src/commands.rs` | One Tauri command per action, each a thin call to `Station` |
| `app/src-tauri/src/runtimes.rs` | The commands of the Runtimes page; downloads send `runtime-progress` events and can be cancelled |
| `app/src-tauri/src/settings.rs` | Opens the Settings window (⌘,) |
| `app/src-tauri/src/menu.rs` | The Settings… item in the menu of the app, on macOS |
| `app/src-tauri/src/tray.rs`, `updates.rs` | The menu bar icon; the update check at start and every four hours |
| `app/src/App.svelte`, `api.ts`, `app.css` | The window and its views, one function per command, the design tokens and shared controls |
| `app/src/lib/station.svelte.ts` | The state of the window and the actions on projects, shared by every view |
| `app/src/lib/*.svelte` | One file per part of the window: `Sidebar`, `ProjectsView`, `ProjectView`, `NewProject`, `LanguageChoice`, `RuntimesView`... |
| `xtask` | `cargo xtask check` |
| `.github/workflows/release.yml` | Builds a new version from `main` into a draft release; `.github/scripts/draft-release.sh` writes that draft |
| `.github/workflows/runtimes.yml` | Builds the PHP runtimes (version × system) into the `runtimes-v1` release |

## Add an action to the app

1. Write the behaviour in `station-core` (usually a method of `Station`) with a test in `crates/station-core/tests`.
2. Add a command in `commands.rs` that calls it, and register it in `generate_handler!` in `main.rs`.
3. Add the matching function in `api.ts`, then use it in the view in `app/src/lib`.

## Support a PHP version or an extension

- A PHP version: add it to the `versions` of `PHP` in `language.rs` and to both matrices of `runtimes.yml`, then run the
  `Runtimes` workflow so that its assets exist before the release.
- Retire a PHP version: remove it from both, and add it to `RETIRED_VERSIONS` in `station.rs`. Its projects move to the
  default version. Its assets stay in the `runtimes-v1` release, since earlier versions of the app download them.
- An extension: add it to `PHP_EXTENSIONS` (Linux, macOS) and to the Windows `php.ini` list in `runtimes.yml`.

## Support a language

1. Its skeleton is in the `orbel` command: an entry in `LANGUAGES.md` of `orbelhq/cli`, in a release. Set `VERSION` in
   `cli.rs` to it: the app downloads that release and no other, to run what it was tested with.
2. Add its entry to `LANGUAGES` in `language.rs`, and the tool that runs it to `TOOLS` in `tools.rs`.
3. Add its manifest to `crates/station-core/tests/languages.rs`, then create, start and stop a project in the app.

Update this layout when a file is added, moved or changes role.

## Rules

- All logic lives in `station-core`; the app only turns errors into text and calls the engine.
- Slow work (downloads, Composer) runs in `async` commands, outside the `Station` lock.
- clippy pedantic with `-D warnings`; no `unwrap`, `expect` or `panic` outside tests; no `unsafe`.
- Functions ≤ 30 lines, files ≤ 300 lines, ≤ 4 parameters, nesting ≤ 3, lines ≤ 120 characters.
- Every behaviour change in `station-core` has a test.
- A new language is one entry in `LANGUAGES` (`language.rs`) and its tool in `TOOLS` (`tools.rs`). PHP alone has a
  runtime and a server of its own; the others go through `orbel serve`, and nothing else names them.
- Interface: Orbel design tokens from `app.css` only (Sora, JetBrains Mono, ink, cream, flare, ion), no shadow, no gradient.
  Sizes follow the macOS layout of the app: 32 px controls, 52 px toolbars, 24 px vertical and 32 px side margins.
- Keep it small: no feature, option or dependency that nobody uses yet.
- Code, comments and messages in English. Commits follow Conventional Commits.
- A pull request holds exactly one commit and targets `develop`, the default branch. `main` holds what is published:
  only a release, or an urgent fix, targets it.
