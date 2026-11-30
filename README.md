# SigmaOS-arch-bugtracker

SigmaOS arch-bugtracker component - Arch bug tracking and issue management.

## Features

- Bug tracking with severity levels (critical, high, medium, low, trivial)
- Bug status tracking (open, confirmed, in-progress, resolved, closed)
- Package-based bug listing
- Severity-based bug listing
- JSON persistence at `$XDG_STATE_HOME/sigmaos/arch-bugtracker.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-arch-bugtracker add <id> <title> <package> <severity> [description]
sigmaos-arch-bugtracker remove <id>
sigmaos-arch-bugtracker list
sigmaos-arch-bugtracker list-package <package>
sigmaos-arch-bugtracker list-severity <severity>
sigmaos-arch-bugtracker save
sigmaos-arch-bugtracker load
```

## License

GPL-3.0-or-later
