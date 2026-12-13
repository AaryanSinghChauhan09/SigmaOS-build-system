# Architecture

## Module Map

```mermaid
graph TD
    CLI["sigma-build CLI\n(src/main.rs)"]
    LIB["sigmaos_build_system library\n(src/lib.rs)"]
    BUILDER["builder module\n(src/builder.rs — BuildSystem)"]
    PACKAGE["package module\n(src/package.rs — PackageBuilder)"]
    VERIFIER["verifier module\n(src/verifier.rs — BuildVerifier)"]
    CHECKSUM["checksum module\n(src/checksum.rs — sha256_file)"]
    TOOLS["tools module\n(src/tools.rs — resolve / run)"]
    ERROR["error module\n(src/error.rs — BuildError)"]
    LOG["tracing subscriber\n(SIGMAOS_LOG env)"]
    EXT["external tools\nSIGMA_BUILD_BIN | SIGMA_DPKG_BUILD_BIN\nSIGMA_RPMBUILD_BIN | SIGMA_TAR_BIN"]

    CLI --> LIB
    CLI --> LOG
    LIB --> BUILDER
    LIB --> PACKAGE
    LIB --> VERIFIER
    LIB --> CHECKSUM
    LIB --> TOOLS
    LIB --> ERROR
    PACKAGE --> TOOLS
    PACKAGE --> CHECKSUM
    TOOLS --> EXT
```

## Cross-Component Diagram

```mermaid
graph LR
    BUILD["SigmaOS-build-system"]
    UPDATE["SigmaOS-update-system"]
    REPO["SigmaOS-repo"]
    SEC["SigmaOS-security-hardening"]
    RECOVERY["SigmaOS-recovery-system"]

    BUILD -->|produces packages| UPDATE
    BUILD -->|publishes to| REPO
    SEC -->|triggers builds| BUILD
    RECOVERY -->|uses built packages| BUILD
```

## Env-Var Override Table

| Variable | Default binary | Used in |
|---|---|---|
| `SIGMA_BUILD_BIN` | `sigma-build` | `PackageBuilder::build_sigma_package` |
| `SIGMA_DPKG_BUILD_BIN` | `dpkg-buildpackage` | `PackageBuilder::build_deb_package` |
| `SIGMA_RPMBUILD_BIN` | `rpmbuild` | `PackageBuilder::build_rpm_package` |
| `SIGMA_TAR_BIN` | `tar` | `PackageBuilder::build_tarball_package` |
| `SIGMAOS_LOG` | `warn` | `tracing_subscriber` in `src/main.rs` |

All overrides are resolved via `tools::resolve(env_var, default)`.

## Error Handling

| Situation | `BuildError` variant | Exit code |
|---|---|---|
| Tool not found | `ToolNotFound(String)` | 1 |
| Tool exits non-zero | `BuildFailed { package, stderr }` | 1 |
| Manifest file missing | `Io(e)` | 1 |
| Invalid target triple | `Config(msg)` | 1 |
| Verification fails | prints to stderr | 1 |
| Unknown command | usage to stderr | 2 |
