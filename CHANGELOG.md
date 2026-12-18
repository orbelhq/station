# Changelog

All notable changes to Orbel Station are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org).

## [Unreleased]

### Added

- `Runtimes` workflow: builds static FrankenPHP binaries for PHP 8.2, 8.3, 8.4 and 8.5 on Linux (x86_64, aarch64)
  and macOS (Apple silicon, Intel), and attaches them to the `runtimes-v1` release.
- Prototype of the desktop app on macOS and Linux: create a project from `orbel/php` or open an existing one,
  start and stop it on its own local port, follow its logs.
- The first start downloads the static FrankenPHP runtime and Composer into `~/.orbel/station/runtimes`:
  nothing else to install.
