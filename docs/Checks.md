# Checks

```sh
scripts/check.sh                         # rustfmt, trunk build, clippy (native and wasm), tests
scripts/cross-lint.sh                    # clippy for Linux and Windows from a Mac (needs app/ui/dist)
```

`scripts/check.sh` must pass before every commit; the GitHub workflow `.github/workflows/check.yml` runs it too, on macOS, Linux and Windows. The workspace lints (`Cargo.toml`, thresholds in `clippy.toml`) forbid `unsafe`, `unwrap`, `todo!` and printing; every crate opts in with `lints.workspace = true`. User-visible changes get an entry under `## [Unreleased]` in [`CHANGELOG.md`](https://github.com/<<REPO>>/blob/main/CHANGELOG.md).

## Cross-lint

`scripts/cross-lint.sh [linux|windows]` lints the `cfg(linux)` and `cfg(windows)` code on any host with stand-in build tools (C compiler, archiver, resource compiler, pkg-config) that only create empty outputs; nothing is linked or run. CI runs the real checks on macOS, Linux and Windows.

## CI

The workflows call the shared Tauri workflows of [dfuchss/actions](https://github.com/dfuchss/actions/wiki/Tauri-Workflows) at `main`.

- `.github/workflows/check.yml` runs `scripts/check.sh` on macOS, Linux and Windows on push to `main` and on pull requests (required checks `check / Check macOS arm64`, `check / Check Linux x86_64`, `check / Check Windows x86_64`), then debug builds for every platform, kept for two weeks under the run's artifacts. Changes to the documentation only skip both.
- The shared setup action installs the toolchain from `rust-toolchain.toml`, the Rust cache, Trunk and the Tauri CLI (pinned prebuilt via `taiki-e/install-action`).
- Third-party actions are pinned to commit SHAs; Renovate updates them.
- `.github/workflows/docs.yml` mirrors `docs/` into the wiki, see [Releasing](Releasing#wiki).
