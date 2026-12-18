<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/art/orbel-logotype-reverse.svg">
    <img src=".github/art/orbel-logotype.svg" alt="Orbel" width="260">
  </picture>
</p>

<p align="center"><strong>Ship APIs at the speed of thought.</strong></p>

<p align="center">
  <a href="https://github.com/orbelhq/station/actions/workflows/ci.yml"><img src="https://github.com/orbelhq/station/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License"></a>
</p>

## About

Orbel Station is the desktop app that runs [Orbel](https://github.com/orbelhq/php-framework) projects on
your computer in one click. Install the app, create or open a project, press Start: your API answers in the
browser. There is nothing else to install: no PHP, no Composer, no Docker.

> Orbel Station is in early development. It runs on macOS, Linux and Windows (x86_64).

## How It Works

- Each project runs on PHP 8.2, 8.3, 8.4 or 8.5. The first start on a version downloads its runtime:
  [FrankenPHP](https://frankenphp.dev), which is both the web server and the PHP command line (a static
  binary on macOS and Linux, `frankenphp.exe` with the official PHP build on Windows). Composer
  is downloaded once for all versions.
- Each project runs in FrankenPHP worker mode on its own port, from `http://localhost:8000` up, and
  restarts its workers when a PHP file changes.
- With **Use .test domains**, each project also answers on `https://<name>.test`: one FrankenPHP proxy on
  port 443 forwards each domain to its project's port, with certificates from a local authority that the
  system trusts. See [Local Domains](#local-domains).
- Everything lives in `~/.orbel/station` (`%USERPROFILE%\.orbel\station` on Windows): one runtime per PHP
  version in `runtimes/`, the list of projects in `projects.json`, the proxy and its authority in `domains/`.
  Nothing is written in your projects except their `vendor/` folder.

## PHP Runtimes

The [`Runtimes` workflow](.github/workflows/runtimes.yml) builds one FrankenPHP runtime per PHP version
(8.2 to 8.5) and system, with the extensions an Orbel API needs, and attaches them to the `runtimes-v1`
release: a static binary on Linux and macOS, and on Windows a zip of `frankenphp.exe` with the official PHP
build, its DLLs and a `php.ini`. A maintainer runs it by hand from the Actions tab when FrankenPHP or PHP
ships a fix.

## Local Domains

**Use .test domains** asks once for the administrator password (or for confirmation on Windows), for three
things only:

- trusting the local certificate authority (`domains/authority.crt`, created on your machine; its key never
  leaves it), in the macOS keychain, the Linux certificate store or the Windows root store;
- adding the projects' domains to the hosts file (`/etc/hosts`, or `drivers\etc\hosts` on Windows), between
  `# Orbel Station: begin` and `# Orbel Station: end`; nothing else in the file changes;
- on Linux, letting the proxy listen on port 443 (`setcap cap_net_bind_service`).

A project added later asks again, to write its domain to the hosts file. On Linux, Chrome trusts the authority
when `certutil` is installed (`libnss3-tools`); Firefox may ask to accept it once.

## Using the App

| Action | What happens |
| --- | --- |
| **New project** | Type a name, choose the PHP version, pick a folder: the app creates the project from `orbel/php`. |
| **PHP version** | Switches a project to another PHP version; a running project stops and starts again on Start. |
| **Engine** | Shown when the project has a Capsule `compose.yaml`: **Native** runs the app's PHP runtime, **Docker (Capsule)** runs `docker compose up` with the project's port and PHP version. Docker must be installed. |
| **Use .test domains** | Serves every project on `https://<name>.test` as well as its port. |
| **Open a folder** | Adds an existing project: its `composer.json` must require `orbel/framework`. |
| **Start** | Installs the dependencies if `vendor/` is missing, then starts the server. |
| **Stop** | Stops the server. |
| **Menu bar icon** | Opens the window, stops every project, or quits. Closing the window keeps the projects running; quitting stops them. |
| **Remove** | Forgets the project. Its folder stays on disk. |

The logs of a running project show in the main panel.

## Languages

Orbel Station runs Orbel projects in PHP today. Each language is one entry in the `LANGUAGES` table of
`station-core` (its name, the manifest that marks a project, its versions), and each project records its
language and version in `projects.json`. Go, Rust and the next languages join the table with their runtime
when their Orbel skeleton is published.

## Development

You need Rust (stable), Node.js 22 and, on Linux, the WebKitGTK libraries listed in
[the CI workflow](.github/workflows/ci.yml).

```bash
npm --prefix app ci                 # interface dependencies
npm --prefix app run tauri dev      # run the app with live reload
cargo xtask check                   # the only verification command
npm --prefix app run tauri build    # installers in target/release/bundle
```

| Folder | Content |
| --- | --- |
| `crates/station-core` | The engine: runtime download, projects, servers, logs. No user interface. |
| `app/src-tauri` | The desktop app: Tauri commands over `station-core`. |
| `app/src` | The interface, in Svelte and TypeScript. |
| `xtask` | `cargo xtask check`. |

## Releasing

1. Move the `Unreleased` entries of [CHANGELOG.md](CHANGELOG.md) under the new version, and set that version in
   `Cargo.toml` and `app/src-tauri/tauri.conf.json`.
2. Push the tag `vX.Y.Z` on `0.x`. The [`Release` workflow](.github/workflows/release.yml) builds the installers
   and the update files into a draft release.
3. Read the draft and publish it: installed apps find the new version at their next start.

The workflow needs the `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets, which sign
the updates; its public key is in `tauri.conf.json`. With the `APPLE_*` secrets, it also signs and notarizes the
macOS app.

## Contributing

Thank you for considering contributing! Read [CONTRIBUTING.md](CONTRIBUTING.md).

## Code of Conduct

Please read and respect the [Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).

## Security Vulnerabilities

Please do not open a public issue for a security problem: follow the
[security policy](https://github.com/orbelhq/php-framework/security/policy).

## License

Open source software licensed under the [MIT license](LICENSE).
