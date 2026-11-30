# AGENTS.md — SigmaOS-arch-bugtracker

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: Arch bug tracking and issue management for package bug reports
**Interconnects with**:
- SigmaOS-pacman (package bug reports)
- SigmaOS-arch-security (security vulnerability correlation)
- SigmaOS-audit-manager (audit event correlation)
- SigmaOS-reflector (mirror-related issues)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain bug-first design with severity and status tracking
2. **Testing**: Add integration tests with GitHub/GitLab issue API patterns
3. **Performance**: Optimize for large bug databases (10k+ bugs)
4. **Security**: Validate bug IDs and package names to prevent injection
5. **Interconnectivity**: Integrate with SigmaOS-pacman for automatic bug filing

## Inspiration from Open Source Components

Architecture inspired by:
- Arch Linux Bug Tracker (issue management)
- Debian BTS (Bug Tracking System)
- Red Hat Bugzilla (enterprise bug tracking)
