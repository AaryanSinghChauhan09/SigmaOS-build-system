# Changelog

This page mirrors [`CHANGELOG.md`](../CHANGELOG.md) in the repository root.

---

# Changelog

All notable changes to `SigmaOS-build-system` are documented here.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) format.
SigmaOS uses a rolling-release model; version numbers reflect significant
capability milestones, not release cycles.

## [Unreleased]

## [0.2.0] - 2024-12-13

### Added
- `src/tools.rs`: `resolve(env_var, default)` and `run(bin, args, cwd)` for
  mockable external tool invocations.
- `src/checksum.rs`: `sha256_file(path)` using pure-Rust `sha2` crate;
  eliminates the `sha256sum` shell-out.
- `BuildError::ToolNotFound(String)` variant for missing executables.
- `BuildError::BuildFailed { package, stderr }` struct variant replacing
  the former tuple variant; captures tool stderr.
- Env-var overrides `SIGMA_DPKG_BUILD_BIN`, `SIGMA_RPMBUILD_BIN`,
  `SIGMA_TAR_BIN` for all external package builder tool invocations.
- `BuildSystem::clean_at(root: &Path)` accepts explicit root directory;
  no longer deletes relative to process CWD.
- `BuildSystem::new_with_root(manifest, root)` constructor for passing the
  manifest's parent directory as build root.
- `--json` flag on `info` and `build` subcommands (uses `serde_json`).
- `tracing` and `tracing-subscriber` (env-filter) replace `log`/`env_logger`;
  controlled by `SIGMAOS_LOG` env var.
- `[[bin]]` section in `Cargo.toml` for `sigma-build` binary.
- `proptest = "1"` dev-dependency; 4 property-based tests added.
- 5 integration tests covering env-var overrides, sha256, and clean.
- Mock scripts `tests/mock_dpkg.sh`, `tests/mock_tar.sh`,
  `tests/mock_rpmbuild.sh` for CI and local testing.
- `.github/workflows/ci.yml` with fmt / clippy / build / test / audit jobs.
- `COMPONENT.toml` `[cross_references]` and `[capabilities]` sections.
- `wiki/` directory with 6 pages.

### Changed
- `PackageResult.version` now comes from `BuildManifest.version` instead
  of the hardcoded literal `"1.0.0"`.
- `build_package` signature gains a `version: &str` parameter.
- Output file names embed the manifest version for all four package formats.
- `Cargo.toml` version bumped to `0.2.0`.
- `README.md` rewritten; placeholder/unclassified wording removed.

### Removed
- `log` and `env_logger` crate dependencies.
- External `sha256sum` invocation.

## [0.1.0] - 2024-12-02

### Added
- Initial SigmaOS build-system component: `BuildSystem`, `PackageBuilder`,
  `BuildVerifier`, `BuildManifest`, four package formats, 15 unit tests.
