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

Orbel Station is the desktop app that runs your [Orbel](https://github.com/orbelhq) projects on your computer. Open a
project, press **Start**, and your API answers in the browser. With Station, you can:

- Run several projects side by side, each at its own address.
- Work in PHP without installing PHP, Composer or Docker: the app brings what it needs.
- Work in Go, Node.js, Rust or Kotlin with the tools of your computer. The app finds them, and says what is missing.
- Read the logs of each project as they arrive.
- Give each project a secure local address, such as `https://shop.test`.
- Run a project in Docker instead, when it has a `compose.yaml`.

> [!IMPORTANT]
> Orbel is under active development. **New project** will work again with its first official version. Until then,
> Station runs the projects that you already have.

## Installation

Download the file for your system from the [latest release](https://github.com/orbelhq/station/releases/latest), then
open it:

| System | File |
| --- | --- |
| macOS, on Apple silicon | `.dmg` |
| Windows, 64-bit Intel or AMD | `-setup.exe` |
| Linux, 64-bit Intel or AMD | `.AppImage` or `.deb` |

Station then finds its own updates.

## Running a Project

1. Press **Open a folder**, and choose the folder of your project.
2. Press **Start**. The first time takes longer, because the app gets what the project needs.
3. Open the address that the app shows, such as `http://localhost:8000`.

Closing the window keeps your projects running: Station stays in the menu bar, where you can open it again, stop every
project or quit. Quitting stops them all. **Remove** only takes a project off the list, and its files stay on your disk.

## Local Domains

**Use .test domains** gives each project an address in `https://`, next to the usual one. Your system asks for your
permission, because Station then changes these things on your computer:

- It adds a certificate authority, made on your computer and limited to `.test` addresses, to those that your system
  trusts.
- It writes the addresses of your projects in the hosts file, between two marks, and leaves the rest as it is.
- On Linux, it lets its own web server use port 443.

## Your Files

Station keeps its files in `~/.orbel/station`, or `%USERPROFILE%\.orbel\station` on Windows. In your projects, it only
adds the dependencies and what the tools of the language build.

## Contributing

Thank you for considering contributing to Orbel! The [contribution guide](CONTRIBUTING.md) explains how to help, and
what we expect from a change.

## Code of Conduct

To keep the Orbel community welcoming to all, please read and respect the
[Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).

## Security Vulnerabilities

Please do not open a public issue for a security problem: follow the
[security policy](https://github.com/orbelhq/php-framework/security/policy).

## License

Orbel is open source software licensed under the [MIT license](LICENSE).
