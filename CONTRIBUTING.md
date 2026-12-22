# Contributing to Orbel Station

Thank you for helping. Work on your own fork, one branch per change, from the default branch `0.x`.
[AGENTS.md](AGENTS.md) shows where each part of the app lives and how to extend it.

```bash
git clone https://github.com/<you>/station.git && cd station
git switch -c fix/port-reuse
npm --prefix app ci
cargo xtask check   # must pass
git commit -s -m "fix(core): reuse the port of a removed project"
```

## Definition of done

- `cargo xtask check` passes: interface build and type check, rustfmt, clippy pedantic, tests.
- Every behaviour change in `crates/station-core` comes with a test.
- No `unwrap`, `expect` or `panic` outside tests, no `unsafe`.

## Commits

A pull request holds exactly one commit, following Conventional Commits. The `Single commit` check
enforces it, and pull requests are merged with "Squash and merge".

New features start as an issue titled `RFC: ...` in the [core repository](https://github.com/orbelhq/php-framework/issues).

## PHP runtimes

The [`Runtimes` workflow](.github/workflows/runtimes.yml) builds one FrankenPHP runtime per PHP version
(8.2 to 8.5) and system, with the extensions an Orbel API needs, and attaches them to the `runtimes-v1`
release: a static binary on Linux and macOS, and on Windows a zip of `frankenphp.exe` with the official PHP
build, its DLLs and a `php.ini`. A maintainer runs it by hand from the Actions tab when FrankenPHP or PHP
ships a fix.

## Releasing

1. Move the `Unreleased` entries of [CHANGELOG.md](CHANGELOG.md) under the new version, and set that version in
   `Cargo.toml` and `app/src-tauri/tauri.conf.json`.
2. Push the tag `vX.Y.Z` on `0.x`. The [`Release` workflow](.github/workflows/release.yml) builds the installers
   and the update files into a draft release.
3. Read the draft and publish it: installed apps find the new version at their next start.

The workflow needs the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets, which sign
the updates; its public key is in `tauri.conf.json`. With the `APPLE_*` secrets, it also signs and notarizes the
macOS app.

## PHP runtimes

The [`Runtimes` workflow](.github/workflows/runtimes.yml) builds one FrankenPHP runtime per PHP version
(8.2 to 8.5) and system, with the extensions an Orbel API needs, and attaches them to the `runtimes-v1`
release: a static binary on Linux and macOS, and on Windows a zip of `frankenphp.exe` with the official PHP
build, its DLLs and a `php.ini`. A maintainer runs it by hand from the Actions tab when FrankenPHP or PHP
ships a fix.

## Releasing

1. Move the `Unreleased` entries of [CHANGELOG.md](CHANGELOG.md) under the new version, and set that version in
   `Cargo.toml` and `app/src-tauri/tauri.conf.json`.
2. Push the tag `vX.Y.Z` on `0.x`. The [`Release` workflow](.github/workflows/release.yml) builds the installers
   and the update files into a draft release.
3. Read the draft and publish it: installed apps find the new version at their next start.

The workflow needs the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets, which sign
the updates; its public key is in `tauri.conf.json`. With the `APPLE_*` secrets, it also signs and notarizes the
macOS app.

## PHP runtimes

The [`Runtimes` workflow](.github/workflows/runtimes.yml) builds one FrankenPHP runtime per PHP version
(8.2 to 8.5) and system, with the extensions an Orbel API needs, and attaches them to the `runtimes-v1`
release: a static binary on Linux and macOS, and on Windows a zip of `frankenphp.exe` with the official PHP
build, its DLLs and a `php.ini`. A maintainer runs it by hand from the Actions tab when FrankenPHP or PHP
ships a fix.

## Releasing

1. Move the `Unreleased` entries of [CHANGELOG.md](CHANGELOG.md) under the new version, and set that version in
   `Cargo.toml` and `app/src-tauri/tauri.conf.json`.
2. Push the tag `vX.Y.Z` on `0.x`. The [`Release` workflow](.github/workflows/release.yml) builds the installers
   and the update files into a draft release.
3. Read the draft and publish it: installed apps find the new version at their next start.

The workflow needs the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets, which sign
the updates; its public key is in `tauri.conf.json`. With the `APPLE_*` secrets, it also signs and notarizes the
macOS app.
