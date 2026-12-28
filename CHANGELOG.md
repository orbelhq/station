# Changelog

All notable changes to Orbel Station are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org).

## [Unreleased]

### Changed

- The app has the new logo of Orbel, an armadillo, in its icon, its window and the menu bar. Orbi, the mascot, is an
  armadillo too.

## [0.4.0] - 2026-12-25

### Added

- Projects in Go, Node.js, Rust and Kotlin: create, open, start and stop them as those in PHP. They run on the tools
  of the computer, which the app finds in the `PATH` of the terminal and checks; a tool that is missing or too old shows
  with where to get it. Docker runs them too, with their `compose.yaml`.
- A project shows **Starting** until it answers, and can be stopped meanwhile.
- The Runtimes page finds Node.js, Java and Git too. A missing tool is in red only when a project needs it.

### Changed

- Stopping a project, or the app, lets its server finish its requests, for 5 seconds at most, and stops every process
  that it started.
- The logs show the fields of the JSON lines of the Orbel API, such as the path and the status of a request.

### Fixed

- A project no longer starts on a port that another program listens on: it fails with **Port in use**. In PHP it showed
  **Running** when that program was FrankenPHP or Caddy.
- **Open in browser**, and the links to get a missing tool, open their page: the app refused every address.
- On macOS, the app finds the Rust of the rustup that Homebrew installs.

## [0.3.0] - 2026-12-24

### Added

- The app looks for a new version every 4 hours, and no longer only at its start. The settings have a
  **Check for updates** button, and show what changed in the new version.

### Changed

- The settings icon is a toothed gear: the previous one looked like a sun.

### Fixed

- The project cards keep their content inside in a small window: they take fewer columns instead of shrinking.
- Opening Orbel Station a second time brings back the window of the first one.
- On Windows, the app no longer closes by itself to install an update: it waits for **Restart to update**.

## [0.2.1] - 2026-12-24

### Fixed

- macOS opens the downloaded app without blocking it: the app is signed and notarized by Apple.

## [0.2.0] - 2026-12-24

### Added

- Projects page: a card for each project (status, PHP version, engine, port, uptime or last run, start and stop),
  a list view, filters by status, a search (⌘K), and a menu with shortcuts (start, logs, open in editor, show the
  folder, copy the address, remove).
- Project page: overview, logs with time, level, filter, copy and download, details, and the project's settings;
  shortcuts ⌘R, ⌘., ⌘B, ⌘L, ⌘E.
- New project sheet (⌘N): name, language, PHP version, location, then each step of the creation with its progress.
- Runtimes page: install, cancel and remove each PHP version with its exact version and projects, and Go, Rust and
  Docker found on the computer.
- Settings window (⌘,): open at login, menu bar icon, PHP version and folder of new projects, `.test` domains,
  updates.
- The settings open from the sidebar, the menu bar icon and, on macOS, the menu of the app, not only with ⌘,.
- A first-launch screen, and a macOS window with the traffic lights in the sidebar.

### Changed

- A server that stopped by itself shows as an error, with its reason, such as "Port in use".
- The `.test` domains set up with 0.1.0 are off after the update: turn them back on in the settings to get the new
  authority (see Security). Until then, each project answers on its `localhost` port.

### Removed

- PHP 8.2 and 8.3: Orbel 3 needs PHP 8.4. A project on one of them, and the version of new projects, move to PHP 8.4
  at the first start of the app, which also deletes their runtimes. The project's own files do not change.

### Security

- The `.test` domains answer this computer alone, and no longer the other devices of its network.
- The Windows runtime is unpacked with `zip` 9.10, whose earlier versions could write outside the target folder when an
  archive was crafted for it. The archives of Orbel Station, downloaded from its own releases, are not.
- The local certificate authority is limited to web servers under `.test`. The one of 0.1.0 could sign a certificate
  for any domain, and its key stayed on the computer, readable by other accounts for a moment at its creation. The new
  key is never written; only its issuer's is, with the same limits and readable by its owner alone from the start.
- The first start deletes the authority of 0.1.0 and its key. On Linux and Windows, turning the domains back on also
  removes it from the trusted certificates. If you do not turn them back on, or on macOS, remove "Orbel Station Local
  Authority" there yourself: a copy of its key, if anyone made one, would still be trusted.

### Fixed

- Creating a project works with the current skeleton, whose `orbel ai install` script needs the dependencies: Composer
  installs them in the same step. A creation that fails leaves no folder behind, so "Try again" works.
- On macOS, the icon in the Dock brings the main window back once it was closed.
- The first-launch screen always shows **Open a folder**, not only once the `.test` domains are on.
- Creating a project no longer stops on the skeleton's `post-root-package-install` script: the `php` command of
  the runtime drops the `-d` options that Composer puts before `@php` code, which FrankenPHP's PHP CLI refuses,
  and runtimes installed by 0.1.0 get the new command on their next use.
- `/etc/hosts` is never replaced when it cannot be read: the setup of the `.test` domains stops with an error.
- A project gets its line in `/etc/hosts` when its domain ends another one: `shop.test` was missed beside
  `my-shop.test`. Two projects never share a domain: `my-app` beside `my_app` is `my-app-2`.
- The window stays alive while the system asks for the administrator password or a server stops.
- The logs go on after a line that is not UTF-8, which stopped them and could block the server.
- Two projects that start at once download their PHP version once, and a crash while Station saves its
  projects or its settings keeps the previous ones.
- Runtimes page: a download that the start of a project began no longer shows for ever once it ended.
- A setting changed in one window shows in the other, which no longer puts the previous ones back.
- "See the logs" in the menu of a project opens its logs, not its overview.
- **Use .test domains** works on macOS: the local authority is trusted in the user's session, which shows the
  system's password window, since macOS refuses to change trust settings from an administrator script.
  The authority goes to the login keychain too, where every program finds it.
- An Orbel API in debug answers on its `.test` domain: it refused every name but `localhost`.

## [0.1.0] - 2026-12-18

### Added

- Languages: projects record their language and version (`language`, `version` in `projects.json`; older files
  with `php` still load), and every language is one entry in a `LANGUAGES` table, ready for Go and Rust.
- Local domains: **Use .test domains** serves each project on `https://<name>.test` through one FrankenPHP proxy
  on port 443, with a local certificate authority trusted by the system, after a single administrator prompt.
- `Runtimes` workflow: Windows x86_64 runtimes for PHP 8.4 and 8.5, `frankenphp.exe` built against the official
  PHP build and zipped with it.
- Windows (x86_64): the app runs and updates itself on Windows, with an installer built on release; the
  runtime is a zip unpacked on first use, background programs open no console window, and the `.test` domains
  work there too (Windows root store, hosts file, elevated PowerShell).
- Docker engine: a project with a Capsule `compose.yaml` can run with `docker compose` instead of the app's runtime,
  on the same port and PHP version; Stop stops its containers.
- The logs of a server that stopped by itself stay visible, so the reason shows.
- Automatic updates: at startup the app installs a newer published version in the background and offers to restart.
- `Release` workflow: a `vX.Y.Z` tag builds the macOS (Apple silicon) and Linux (AppImage, .deb) installers
  and the signed update files into a draft release; macOS builds are signed and notarized once the Apple secrets exist.
- PHP version per project: 8.2, 8.3, 8.4 or 8.5, chosen when the project is created and changed at any time;
  each version's runtime downloads on first use into `~/.orbel/station/runtimes/php<version>`.
- Menu bar icon: open the window, stop every project or quit. Closing the window keeps the projects running.
- `Runtimes` workflow: builds static FrankenPHP binaries for PHP 8.2, 8.3, 8.4 and 8.5 on Linux (x86_64, aarch64)
  and macOS (Apple silicon), and attaches them to the `runtimes-v1` release.
- Prototype of the desktop app on macOS and Linux: create a project from `orbel/php` or open an existing one,
  start and stop it on its own local port, follow its logs.
- The first start downloads the static FrankenPHP runtime and Composer into `~/.orbel/station/runtimes`:
  nothing else to install.

[Unreleased]: https://github.com/orbelhq/station/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/orbelhq/station/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/orbelhq/station/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/orbelhq/station/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/orbelhq/station/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/orbelhq/station/releases/tag/v0.1.0
