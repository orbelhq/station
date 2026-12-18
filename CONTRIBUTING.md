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
