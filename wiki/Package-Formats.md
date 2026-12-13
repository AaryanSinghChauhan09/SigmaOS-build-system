# Package Formats

`SigmaOS-build-system` produces four package formats from a single build
manifest. Each format delegates to an external tool that is overridable via
an environment variable.

## Format Overview

| Format | `PackageFormat` variant | Env-var override | Default tool | Output filename pattern |
|---|---|---|---|---|
| SigmaPkg | `SigmaPkg` | `SIGMA_BUILD_BIN` | `sigma-build` | `<name>-<version>-x86_64.sigma.pkg.zst` |
| Deb | `Deb` | `SIGMA_DPKG_BUILD_BIN` | `dpkg-buildpackage` | `<name>_<version>_amd64.deb` |
| RPM | `Rpm` | `SIGMA_RPMBUILD_BIN` | `rpmbuild` | `<name>-<version>-1.x86_64.rpm` |
| Tarball | `Tarball` | `SIGMA_TAR_BIN` | `tar` | `<name>-<version>.tar.gz` |

## SigmaPkg

The native SigmaOS package format. The build tool is invoked with
`--force --no-confirm` from the package source directory.

```sh
# Default invocation (via tools::run)
sigma-build --force --no-confirm
# Override
SIGMA_BUILD_BIN=/path/to/sigma-build sigma-build --manifest build.toml build
```

## Deb

Produces a Debian-compatible package using the standard package builder tool.
Arguments: `-b -uc -us`.

```sh
# Override for testing
SIGMA_DPKG_BUILD_BIN=tests/mock_dpkg.sh cargo test
```

## RPM

Produces an RPM-compatible package. Arguments: `-ba --define _topdir <build_dir>`.

```sh
# Override for testing
SIGMA_RPMBUILD_BIN=tests/mock_rpmbuild.sh cargo test
```

## Tarball

Creates a `.tar.gz` archive of the source directory using the standard archive
tool. Arguments: `-czf <output> -C <source_dir> .`.

The output path is resolved to an absolute path before being passed to the
tool, so the tool works correctly regardless of its working directory.

```sh
# Override for testing
SIGMA_TAR_BIN=tests/mock_tar.sh cargo test
```

## Checksum

After every successful build, `checksum::sha256_file(output_path)` is called
to produce a lowercase hex SHA-256 digest stored in `PackageResult.checksum`.
This uses the `sha2` Rust crate — no shell-out to external tools.
