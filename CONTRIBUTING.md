# Contributing to Orbel Station

Thank you for helping. This guide is for Station, the desktop app that runs Orbel projects.

## How to Help

- **Share a need, or report a bug.** Open an [issue](https://github.com/orbelhq/php-framework/issues) and say that it is
  about Station. All issues go there, whatever the repository. For a bug, give what you did, what the app
  showed, and your system.
- **Send a change.** Open an issue before you write the code, so that we agree on the design first.
  The [shared guide](https://github.com/orbelhq/.github/blob/main/CONTRIBUTING.md#send-a-change) then gives the steps,
  from your fork to the merge.

For a security problem, never open a public issue: follow the
[security policy](https://github.com/orbelhq/php-framework/security/policy).

## What We Expect from the Code

- **One source of truth.** What creates, checks or runs a project belongs to the
  [`orbel` command](https://github.com/orbelhq/cli). Station calls it, and does not do the work a second time.
- **Five languages, one app.** What Station does for one language, it does for PHP, Go, Rust, Node.js and Kotlin, and it
  is tested on the five.
- **Linux, macOS and Windows.** A change works on the three.
- **Clear errors.** A message says what to fix.
- **Nothing is lost.** A file that someone changed is never overwritten.
- **The simplest form.** Three parameters at most, short functions, and no useless layer.
- **The standard library first,** then a recognized library, then our own code.
- **The test before the code,** and it fails first.

## Commits

- `main` is the only long-lived branch, and is always ready to be released. Start your branch from it. A release is a
  tag.
- One pull request holds one change, in one commit that follows
  [Conventional Commits](https://www.conventionalcommits.org).
- Sign off your commits with `git commit -s`: contributions are accepted under the
  [Developer Certificate of Origin](https://developercertificate.org).
- Everyone who takes part follows the
  [Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).
