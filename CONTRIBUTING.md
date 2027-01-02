# Contributing

Thank you for improving ThreatFlux Hashing. Bug reports, documentation fixes,
tests, and focused implementation changes are welcome.

By participating, you agree to follow the
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Report security issues privately as
described in [`SECURITY.md`](SECURITY.md).

## Before opening an issue

- Search existing issues and pull requests.
- Confirm the behavior on the latest release or `main`.
- Reduce bugs to a small reproducible example when possible.
- Include the Rust version, crate version, enabled features, algorithm, and
  platform.

Do not include secrets or sensitive file contents in a public report. A digest
of sensitive data is itself sensitive.

## Development workflow

1. Fork the repository and create a branch from `main`.
2. Make one focused change with tests and documentation.
3. Run the [local checks](#local-checks).
4. Review the diff for generated files, credentials, and unrelated edits.
5. Open a pull request explaining the problem, approach, compatibility impact,
   and validation performed.

Use clear commit messages written in the imperative mood. Commit subjects follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), because
release automation derives the next version from them: `fix:` produces a patch,
`feat:` a minor, and a `!` suffix or `BREAKING CHANGE:` trailer a major release.

## Development setup

`rust-toolchain.toml` pins the development compiler, with clippy and rustfmt.
The minimum supported Rust version is `rust-version` in `Cargo.toml` (1.95.0),
and CI checks the crate against it.

The crate needs no system libraries. The checks use two Cargo tools:

```bash
cargo install --locked cargo-audit cargo-deny
```

`pre-commit-template` is an optional Git hook. If you have no `pre-commit` hook yet,
copy it from the repository root:

```bash
cp -n pre-commit-template .git/hooks/pre-commit
chmod +x .git/hooks/pre-commit
```

The hook runs formatting, Clippy, tests, `cargo deny check` and a build, and
rejects staged files over 10MB, `TODO`-style markers in staged Rust files and
likely secrets. Audit and documentation problems only warn.

## Local checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo clippy --all-targets --no-default-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --no-default-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps --locked
cargo audit --deny warnings
cargo deny check
cargo bench            # optional, CI does not run benchmarks
```

CI also checks the feature powerset with cargo-hack, public API compatibility
with cargo-semver-checks on pull requests, and tests on macOS and Windows.

## Pull-request checklist

- [ ] Public behavior and compatibility impact are documented.
- [ ] Tests cover new behavior and regressions.
- [ ] Default, no-default, and all-feature configurations pass.
- [ ] Digest values for existing algorithms are unchanged, or the change is
      called out as breaking.
- [ ] Formatting, Clippy, test, and dependency-policy checks pass.
- [ ] No generated build output or sensitive sample data is included.

## Release process

After CI and Security pass on `main`, the ThreatFlux auto-release workflow uses
conventional commits since the last tag to determine the next version. When a
release is due, it opens or updates a release pull request with the version
bump, which also moves the `Unreleased` entries of `CHANGELOG.md` into a dated
section. A code owner reviews the proposal before merge. After CI and Security
pass on the merged release commit, the workflow publishes its tag and GitHub
Release, also if `main` has moved on by then. If a check fails there, the Auto
Release run names the version and fails, or only warns if both checks also
started for a newer commit. The workflow refuses to tag a later commit with
that version. Do not bump the version by hand in a pull request.

The release tag starts the `Release` workflow (`release.yml`). It builds and
tests the crate on every supported target, generates a CycloneDX SBOM, publishes
the crate to crates.io with [trusted publishing](https://crates.io/docs/trusted-publishing)
(a short-lived token from the workflow's OIDC identity in the `crates-io`
environment; no registry token is stored in the repository), and attaches the
published `.crate`, its checksum, and the SBOM to the GitHub Release.

To rehearse a release without publishing anything, run the `Release` workflow
from the Actions tab with `dry_run` enabled, or:

```bash
gh workflow run release.yml --ref main -f dry_run=true
```

`Auto Release` also accepts `dry_run` to report the version it would release.
