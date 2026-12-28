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

You need Rust (stable), Node.js 22 and, on Linux, the WebKitGTK libraries listed in
[the CI workflow](.github/workflows/ci.yml).

```bash
npm --prefix app run tauri dev      # run the app with live reload
npm --prefix app run tauri build    # installers in target/release/bundle
```

## How the app works

- A PHP project runs on a [FrankenPHP](https://frankenphp.dev) that the app downloads, one per PHP version: it is both
  the web server and the PHP command line. Composer is downloaded once for all versions. FrankenPHP restarts its
  workers when a file changes.
- The other languages go through the [`orbel` command](https://github.com/orbelhq/cli), which the app downloads once, in
  the version that it was tested with. They run on the tools of the computer, and a change in the code needs a stop and
  a start.
- A folder is an Orbel project when its manifest names the framework: `composer.json`, `go.mod`, `package.json`,
  `Cargo.toml` or `build.gradle.kts`.
- Each project has its own port, from 8000 up.
- `~/.orbel/station` holds the runtimes in `runtimes/`, the list of projects in `projects.json`, and the proxy with its
  authority in `domains/`.

The `.test` domains go through one FrankenPHP proxy on port 443, which forwards each domain to the port of its project.
Turning them on touches the system in three places, and nowhere else:

- **The trusted certificates.** The local authority, `domains/authority.crt`, goes in the macOS keychain, the Linux
  certificate store or the Windows root store. It is limited to web servers under `.test`. Its own key is never written:
  only the key of its issuer is, in `domains/issuer.key`, with the same limits. On Linux, Chrome trusts it when
  `certutil` is installed (`libnss3-tools`), and Firefox may ask to accept it once.
- **The hosts file.** The app writes between `# Orbel Station: begin` and `# Orbel Station: end`. A project added later
  asks for the password again, to write its domain there.
- **Port 443, on Linux.** The app runs `setcap cap_net_bind_service` on FrankenPHP.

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
