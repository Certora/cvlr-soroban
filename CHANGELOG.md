# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Removed

### Fixed


## [0.5.0] - 2026-12-16

### Changed
  - `soroban-sdk` 30.0.0: this line serves contracts on sdk 30. Building a contract on sdk 30
    needs `STELLAR_CLI_VERSION` set to the stellar-cli version (30.0.0 or later), which the
    sdk's build script checks.
  - The `cvlr` core crates come from their crates.io release (0.6.6) instead of a git branch,
    so a build of this crate no longer moves when that branch does.
  - `#[rule]` ends the rule with `cvlr_vacuity_check!()`, as `cvlr`'s `#[rule]` does, so the Prover's rule-sanity
    check can report a rule whose end no execution reaches. An early `return` skips it.

### Fixed
  - `cvlr-soroban` builds for `wasm32v1-none` again: the workspace's `cvlr-nondet` and `cvlr-log` dependencies
    set `default-features = false` once more, so `cvlr-nondet`'s `std` feature is off.


## [0.4.0] - 2025-03-17

### Added
  - Release package on crates.io

### Changed

### Removed

[unreleased]: https://github.com/Certora/cvlr/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/Certora/cvlr/releases/tag/v0.4.0