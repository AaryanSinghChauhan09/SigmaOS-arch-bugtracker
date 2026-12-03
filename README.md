# SigmaOS-bugtracker

SigmaOS bugtracker component - SigmaOS bug tracking and issue management.

## Features

- Bug tracking with severity levels (critical, high, medium, low, trivial)
- Bug status tracking (open, confirmed, in-progress, resolved, closed)
- Package-based bug listing
- Severity-based bug listing
- JSON persistence at `$XDG_STATE_HOME/sigmaos/bugtracker.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-bugtracker add <id> <title> <package> <severity> [description]
sigmaos-bugtracker remove <id>
sigmaos-bugtracker list
sigmaos-bugtracker list-package <package>
sigmaos-bugtracker list-severity <severity>
sigmaos-bugtracker save
sigmaos-bugtracker load
```

## License

GPL-3.0-or-later
