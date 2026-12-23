# SigmaOS-build-system

`SigmaOS-build-system` is a Rust library and CLI binary (`sigma-build`) that
orchestrates reproducible package builds for SigmaOS across four output formats:
SigmaPkg (native), Deb, RPM, and Tarball.

Every external tool call (package builder, archive tool) is overridable via an
environment variable so the build pipeline is fully testable without root or
real packaging tools installed.

## Quick Start

```sh
# Build from a manifest
sigma-build --manifest build.toml build

# Show manifest info as JSON
sigma-build --manifest build.toml info --json

# Verify a previous build
sigma-build --manifest build.toml verify

# Remove build artifacts
sigma-build --manifest build.toml clean
```

## Build Manifest

Create a `build.toml`:

```toml
name = "sigmaos-tools"
version = "0.2.0"
description = "SigmaOS core tools"
packages = ["sigmaos-mirror", "sigmaos-update"]

[build_options]
parallel = true
clean = false
verbose = false
reproducible = true
# target = "aarch64-unknown-linux-gnu"  # optional cross-compilation target
```

## Subcommands

| Command | Description |
|---|---|
| `info` | Print manifest summary. Add `--json` for machine-readable output. |
| `build` | Build all packages listed in the manifest. Add `--json` for JSON output. |
| `verify` | Verify build outputs match the manifest without rebuilding. |
| `clean` | Remove `build/` and `target/` directories under the manifest's directory. |

## Environment Variables

| Variable | Default | Purpose |
|---|---|---|
| `SIGMAOS_LOG` | `warn` | Structured log level (`error`, `warn`, `info`, `debug`, `trace`). |
| `SIGMA_BUILD_BIN` | `sigma-build` | Override the SigmaPkg build tool. |
| `SIGMA_DPKG_BUILD_BIN` | `dpkg-buildpackage` | Override the Deb package builder tool. |
| `SIGMA_RPMBUILD_BIN` | `rpmbuild` | Override the RPM package builder tool. |
| `SIGMA_TAR_BIN` | `tar` | Override the archive tool used for Tarball format. |

All `SIGMA_*_BIN` overrides accept an absolute or PATH-relative binary name.
They are used by the integration test suite with mock scripts in `tests/`.

## Development

```sh
# Build
cargo build

# Run all tests with mock tool overrides
SIGMA_TAR_BIN=tests/mock_tar.sh \
SIGMA_DPKG_BUILD_BIN=tests/mock_dpkg.sh \
SIGMA_RPMBUILD_BIN=tests/mock_rpmbuild.sh \
cargo test

# Format and lint
cargo fmt
cargo clippy -- -D warnings
```

## Supported Cross-Compilation Targets

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `armv7-unknown-linux-gnueabihf`
- `riscv64gc-unknown-linux-gnu`
- `x86_64-unknown-linux-musl`
- `aarch64-unknown-linux-musl`

## What's next

- Declared next milestone: Parallel builds, source fetching (srcinfo parsing), and container-isolated builds
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — consumes packages built here
- [SigmaOS-repo](https://github.com/AaryanSinghChauhan09/SigmaOS-repo) — package repository that publishes build output
- [SigmaOS-recovery-system](https://github.com/AaryanSinghChauhan09/SigmaOS-recovery-system) — snapshot and recovery using built packages
