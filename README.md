<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/orbelhq/art/main/logo/products/orbel-station-reverse.svg">
    <img src="https://raw.githubusercontent.com/orbelhq/art/main/logo/products/orbel-station.svg" alt="Orbel Station" width="400">
  </picture>
</p>

<p align="center"><strong>Production APIs, domain by domain.</strong></p>

<p align="center">
  <a href="https://github.com/orbelhq/station/actions/workflows/ci.yml"><img src="https://github.com/orbelhq/station/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/orbelhq/station/releases"><img src="https://img.shields.io/github/v/release/orbelhq/station?filter=v*" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License"></a>
</p>

## About Orbel Station

Orbel Station is the desktop app that runs [Orbel](https://github.com/orbelhq/php-framework) projects on
your computer in one click. Install the app, create or open a project, press Start: your API answers in the
browser. Projects in PHP need nothing else: no PHP, no Composer, no Docker. Those in Go, Node.js, Rust and Kotlin run on
the tools of your computer, which the app finds and checks.

> **Note:** Orbel Station is in early development.

## Installation

Download the installer of your system from the
[latest release](https://github.com/orbelhq/station/releases/latest):

| System | File |
| --- | --- |
| macOS (Apple silicon) | `.dmg` |
| Linux (x86_64) | `.AppImage` or `.deb` |
| Windows (x86_64) | `-setup.exe` |

The app then finds its next versions by itself, at its start and every 4 hours.

## Using the App

| Action | What happens |
| --- | --- |
| **New project** | Type a name, choose the language, pick a folder: the app creates the project from the Orbel skeleton of the language. |
| **PHP version** | Switches a PHP project to another PHP version; a running project stops and starts again on Start. |
| **Engine** | **Native** runs the app's PHP runtime or your own tools. **Docker**, for a project with a `compose.yaml` (in PHP, the one of Capsule), runs `docker compose up` with the project's port. Docker must be installed. |
| **Use .test domains** | Serves every project on `https://<name>.test` as well as its port. |
| **Open a folder** | Adds an existing project: its manifest must name the Orbel framework, as in [Languages](#languages). |
| **Start** | Installs the dependencies if they are missing, then starts the server. The project shows **Starting** until it answers: the first start of a Go, Rust or Kotlin project builds it. |
| **Stop** | Stops the server. |
| **Menu bar icon** | Opens the window, stops every project, or quits. Closing the window keeps the projects running; quitting stops them. |
| **Remove** | Forgets the project. Its folder stays on disk. |

The logs of a running project show in the main panel.

## How It Works

- Each PHP project runs on PHP 8.4 or 8.5. The first start on a version downloads its runtime:
  [FrankenPHP](https://frankenphp.dev), which is both the web server and the PHP command line (a static
  binary on macOS and Linux, `frankenphp.exe` with the official PHP build on Windows). Composer
  is downloaded once for all versions.
- Each project runs on its own port, from `http://localhost:8000` up. In PHP, FrankenPHP restarts its workers when a
  file changes; in the other languages, stop and start the project to run your changes.
- The other languages go through the [`orbel` command](https://github.com/orbelhq/cli), which the app downloads once:
  `orbel new` creates the project and `orbel serve` runs it, as in a terminal.
- With **Use .test domains**, each project also answers on `https://<name>.test`: one FrankenPHP proxy on
  port 443 forwards each domain to its project's port, with certificates from a local authority that the
  system trusts. See [Local Domains](#local-domains).
- Everything lives in `~/.orbel/station` (`%USERPROFILE%\.orbel\station` on Windows): one runtime per PHP
  version in `runtimes/`, the list of projects in `projects.json`, the proxy and its authority in `domains/`.
  Nothing is written in your projects except their dependencies and what their own tools build.

## Local Domains

**Use .test domains** asks for your password (twice on macOS, a confirmation on Windows), for three
things only:

- trusting the local certificate authority (`domains/authority.crt`, created on your machine), in the macOS
  keychain, the Linux certificate store or the Windows root store. It is limited to web servers under `.test`, and
  its own key is never written: only the key of its issuer is (`domains/issuer.key`), with the same limits and
  readable by you alone;
- adding the projects' domains to the hosts file (`/etc/hosts`, or `drivers\etc\hosts` on Windows), between
  `# Orbel Station: begin` and `# Orbel Station: end`; nothing else in the file changes;
- on Linux, letting the proxy listen on port 443 (`setcap cap_net_bind_service`).

A project added later asks again, to write its domain to the hosts file. On Linux, Chrome trusts the authority
when `certutil` is installed (`libnss3-tools`); Firefox may ask to accept it once.

## Languages

| Language | Runs with | A project is recognized by |
| --- | --- | --- |
| PHP | The app: PHP 8.4 or 8.5 | `orbel/framework` in `composer.json` |
| Go | Go 1.21 or later, which fetches the version of the project | `orbelhq/go-framework` in `go.mod` |
| Node.js | Node.js 26 or later | `@orbel/framework` in `package.json` |
| Rust | [rustup](https://rustup.rs), which fetches the version of the project | `orbel-console` in `Cargo.toml` |
| Kotlin | A JDK 21 | `com.orbelhq.orbel` in `build.gradle.kts` |

Creating a project in any of them but PHP needs Git too. The **Runtimes** page shows what the app found, in the `PATH`
of your terminal and in the usual folders, and where to get what is missing. On Windows, Kotlin projects need the `sh` that
comes with Git.

## Development

You need Rust (stable), Node.js 22 and, on Linux, the WebKitGTK libraries listed in
[the CI workflow](.github/workflows/ci.yml).

```bash
npm --prefix app ci                 # interface dependencies
npm --prefix app run tauri dev      # run the app with live reload
cargo xtask check                   # the only verification command
npm --prefix app run tauri build    # installers in target/release/bundle
```

[AGENTS.md](AGENTS.md) maps the code, layer by layer, and gives the steps to add an action, a PHP
version or an extension.

## Contributing

Thank you for considering contributing to Orbel! Read the [contribution guide](CONTRIBUTING.md). Questions, bugs and
ideas go to the [issues of php-framework](https://github.com/orbelhq/php-framework/issues), whatever the tool.

## Code of Conduct

To keep the Orbel community welcoming to all, please read and respect the
[Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).

## Security Vulnerabilities

Please do not open a public issue for a security problem: follow the
[security policy](https://github.com/orbelhq/php-framework/security/policy).

## License

Orbel is open source software licensed under the [MIT license](LICENSE).
