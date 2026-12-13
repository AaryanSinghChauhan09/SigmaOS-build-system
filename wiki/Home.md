# SigmaOS-build-system Wiki

`SigmaOS-build-system` orchestrates reproducible package builds for SigmaOS.
It is a Rust library and `sigma-build` CLI binary that produces four output
formats: SigmaPkg (native), Deb, RPM, and Tarball.

## Quick Start

```sh
sigma-build --manifest build.toml build
sigma-build --manifest build.toml info --json
```

## Navigation

| Page | Contents |
|---|---|
| [Architecture](Architecture.md) | Module map, cross-component diagram, env-var override table |
| [Development](Development.md) | Build, test, mock scripts, AI-agent rules, known gaps |
| [Package-Formats](Package-Formats.md) | SigmaPkg, Deb, RPM, Tarball details and env-var overrides |
| [Cross-Compilation](Cross-Compilation.md) | Supported targets, `is_cross()`, `cross_env()` usage |
| [Changelog](Changelog.md) | Full version history |

## Component Identity

- **Repository**: `SigmaOS-build-system`
- **Binary**: `sigma-build`
- **Version**: 0.2.0
- **Language**: Rust
- **License**: GPL-3.0-or-later

## Consumed By

- `SigmaOS-update-system` — applies packages produced here
- `SigmaOS-repo` — publishes packages to the repository
- `SigmaOS-security-hardening` — triggers builds for security fixes
- `SigmaOS-config-system` — coordinates configuration-driven builds
