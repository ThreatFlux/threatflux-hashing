# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.7.10] - 2027-01-01

### Changed

- Raised the dependency requirement to `thiserror` 2.0.28. For development and tests,
  `serde_json` is now 1.0.158.

### Fixed

- `calculate_all_hashes` and `calculate_all_hashes_with_config` return
  `HashError::Io` when the file cannot be opened or read. They used to return
  `Ok` with the affected digests set to `None`, the same as for a disabled
  algorithm. Code that treated `None` as "unreadable" must handle the error
  instead.
- `calculate_all_hashes_with_config` rejects a `buffer_size` of zero with
  `HashError::Io` of kind `InvalidInput`. It used to return the digests of an
  empty file, whatever the file held. A size above `isize::MAX` is rejected in the
  same way; it caused a panic in the hashing task and still fixed the concurrency
  limit of the process. If reserving the memory for a buffer fails, the result is a
  `HashError::Io` of kind `OutOfMemory`. A system that grants more memory than it
  has can still end the process when a large file fills the buffer.
- `calculate_all_hashes_with_config` rejects a `max_concurrent_operations` of
  zero, or above `tokio::sync::Semaphore::MAX_PERMITS`, in the same way. In the
  first call of a process, zero made every hashing call wait forever, and a
  value above the maximum caused a panic.
- A hashing call that is dropped before it ends, as after a timeout, counts for the
  concurrency limit until its file is read. Its reads went on in the background, so
  more files than the limit could be read at the same time.

## [1.7.2 to 1.7.9]

These releases have no entries here. Their notes are on the
[GitHub Releases page](https://github.com/ThreatFlux/threatflux-hashing/releases), and the
link in the heading lists every change.

## [1.7.1] - 2026-10-06

### Changed

- Refreshed every dependency requirement to the latest stable release,
  including `blake3` 1.8.6, `tokio` 1.53.1, `futures` 0.3.33, and `criterion`
  0.8.2 for benchmarks.
- Pinned the development toolchain to Rust 1.97.1 with `rust-toolchain.toml`.
- Releases are published to crates.io with trusted publishing (no stored
  registry token) after the crate builds and tests on Linux (x86_64 glibc and
  musl, aarch64), macOS (Apple silicon and Intel), and Windows; the GitHub
  Release carries the published crate, its checksum, and a CycloneDX SBOM.
- Refreshed the committed `Cargo.lock` to `blake3` 1.8.7 (which no longer
  depends on `arrayref`), `tokio` 1.53.2, `thiserror` 2.0.21, and `futures`
  0.3.34.

### Added

- `CONTRIBUTING.md`, `SECURITY.md`, and `CODE_OF_CONDUCT.md`, matching the
  documentation set used across ThreatFlux crates.
- Build, crate, documentation, license, and MSRV badges in the README.

### Fixed

- The README declared `## Features` twice; the cargo feature list is now
  `## Cargo features`.
- Corrected the re-export comment in `src/lib.rs`, which described `futures`
  while re-exporting `tokio`.

## [1.7.0] - 2026-08-05

### Changed

- Declared the stable 1.7 release line for the hashing API.
- Upgraded `md-5` and `sha2` from 0.10 to 0.11, aligning on RustCrypto
  `digest` 0.11.
- Replaced digest output formatting with an internal lowercase hexadecimal
  encoder for compatibility with the RustCrypto 0.11 output types.
- Updated dependency examples to use version 1.7.0.

### Compatibility

- MD5, SHA-256, and SHA-512 output values remain unchanged.

[Unreleased]: https://github.com/ThreatFlux/threatflux-hashing/compare/v1.7.10...HEAD
[1.7.10]: https://github.com/ThreatFlux/threatflux-hashing/compare/v1.7.9...v1.7.10
[1.7.2 to 1.7.9]: https://github.com/ThreatFlux/threatflux-hashing/compare/v1.7.1...v1.7.9
[1.7.1]: https://github.com/ThreatFlux/threatflux-hashing/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/ThreatFlux/threatflux-hashing/releases/tag/v1.7.0
