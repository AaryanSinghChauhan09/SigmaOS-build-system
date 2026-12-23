# AGENTS — SigmaOS-build-system

Reproducible SigmaOS package builder (sigma-build / Deb / Rpm / Tarball).

Automated agents working on this component must:
- Maintain `#![forbid(unsafe_code)]` where applicable (except low-level kernel/MM/driver modules).
- Keep all code and documentation SigmaOS-native (no foreign distro references).
- Run `cargo test --offline` (with `--lib` for `#![no_std]` kernel crates) before committing.
- Keep `COMPONENT.toml`, `README.md` (`## See Also`), and `tools-sigmaos.sh` up to date.

## Repository Skill

- Read `.agents/skills/sigmaos-build-system-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
