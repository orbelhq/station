# Contributing to Orbel Station

Thank you for helping. Work on your own fork, one branch per change, from the default branch `develop`.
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
enforces it, and pull requests are merged into `develop` with "Squash and merge".

New features start as an issue titled `RFC: ...` in the [core repository](https://github.com/orbelhq/php-framework/issues).

## PHP runtimes

The [`Runtimes` workflow](.github/workflows/runtimes.yml) builds one FrankenPHP runtime per PHP version
(8.4 and 8.5) and system, with the extensions an Orbel API needs, and attaches them to the `runtimes-v1`
release: a static binary on Linux and macOS, and on Windows a zip of `frankenphp.exe` with the official PHP
build, its DLLs and a `php.ini`. A maintainer runs it by hand from the Actions tab when FrankenPHP or PHP
ships a fix.

## Releasing

`develop` receives the work, and `main` holds what is published.

1. In a pull request to `develop`, move the `Unreleased` entries of [CHANGELOG.md](CHANGELOG.md) under the new version,
   and set that version in `Cargo.toml`, `app/package.json` and `app/src-tauri/tauri.conf.json`.
2. Open a pull request from `develop` to `main`, and merge it with "Create a merge commit". The
   [`Release` workflow](.github/workflows/release.yml) builds the installers and the update files into a draft release,
   with the notes of the changelog. A version that is already published builds nothing.
3. Read the draft and publish it: GitHub creates the tag `vX.Y.Z`, and installed apps find the new version.

If a build fails, run its failed jobs again from the Actions tab: they fill the same draft from the same code.

An urgent fix branches from `main` and targets it, with a new version. Then merge `main` back into `develop` through a
pull request, so that the next release keeps the fix.

The secrets belong to the `release` environment of the repository, which only `main` can use. The workflow needs the
`TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets, which sign
the updates; its public key is in `tauri.conf.json`.

It signs and notarizes the macOS app with these secrets, and the macOS job stops before the build when one is missing.
If that job fails, do not publish the draft: Macs refuse to open an app that is not notarized.

| Secret | Value |
| --- | --- |
| `APPLE_CERTIFICATE` | The "Developer ID Application" certificate and its private key: a `.p12` file, in base64 |
| `APPLE_CERTIFICATE_PASSWORD` | The password of the `.p12` file |
| `APPLE_SIGNING_IDENTITY` | The full name of the certificate: `Developer ID Application: <name> (<team ID>)` |
| `APPLE_ID` | The email address of the Apple Developer account |
| `APPLE_PASSWORD` | An app-specific password of that account, from [account.apple.com](https://account.apple.com) |
| `APPLE_TEAM_ID` | The team ID of that account |
