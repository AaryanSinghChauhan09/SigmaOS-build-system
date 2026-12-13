# Development

## Build and Test

```sh
# Standard build
cargo build

# Release build (produces target/release/sigma-build)
cargo build --release

# Run all tests with mock tool overrides (required for integration tests)
SIGMA_TAR_BIN=tests/mock_tar.sh \
SIGMA_DPKG_BUILD_BIN=tests/mock_dpkg.sh \
SIGMA_RPMBUILD_BIN=tests/mock_rpmbuild.sh \
cargo test

# Format
cargo fmt

# Lint (warnings are errors)
cargo clippy -- -D warnings
```

## Mock Scripts

Three mock scripts in `tests/` replace real packaging tools in CI and local tests:

| Script | Replaces | Behaviour |
|---|---|---|
| `tests/mock_dpkg.sh` | package builder tool (deb) | Accepts same flags, prints mock output, exits 0 |
| `tests/mock_tar.sh` | archive tool | Parses `-czf OUTPUT` and creates the output file, exits 0 |
| `tests/mock_rpmbuild.sh` | package builder tool (rpm) | Accepts same flags, prints mock output, exits 0 |

All scripts are committed as executable (`git update-index --chmod=+x`).

Set the env-var overrides to use them:

```sh
export SIGMA_TAR_BIN=tests/mock_tar.sh
export SIGMA_DPKG_BUILD_BIN=tests/mock_dpkg.sh
export SIGMA_RPMBUILD_BIN=tests/mock_rpmbuild.sh
```

## AI-Agent Rules

**Domain**: Package build orchestration for SigmaOS.

**Env-var override convention**: Every call to an external binary MUST go
through `tools::run(&tools::resolve("SIGMA_XYZ_BIN", "default-name"), ...)`.
Never call `Command::new("dpkg-buildpackage")` or similar directly. This
ensures every tool call is mockable in tests without root or real tools.

**No unsafe code**: The crate root has `#![forbid(unsafe_code)]`.

**Logging**: Use `tracing::info!`, `tracing::debug!`, `tracing::warn!`;
never `println!` for structured output or `log::*` macros.

**Checksums**: Use `checksum::sha256_file(path)` only. Never shell out to
`sha256sum` or any external checksum tool.

**Version propagation**: `PackageResult.version` must come from
`BuildManifest.version`, never hardcoded.

**Tests**: All new external tool calls need a corresponding integration test
with a mock script. No test may write outside `std::env::temp_dir()`.

## Current Status

- 33 tests passing (22 unit, 5 integration, 4 property-based, 2 legacy)
- CI: fmt / clippy / build / test / audit
- Version: 0.2.0

## Known Gaps

- **Parallel builds**: `BuildOptions.parallel` is parsed but not implemented;
  packages build sequentially.
- **Source fetching**: No `srcinfo` or `PKGBUILD` parsing; source files must
  already be present in `packages/<name>/`.
- **Reproducibility verification**: `BuildOptions.reproducible` is stored but
  not enforced; checksums from two independent builds are not compared.
- **Container-isolated builds**: Builds run in the host environment; no
  chroot, container, or sandbox support.
