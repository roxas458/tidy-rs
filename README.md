# tidy-rs

[![Build Status](https://github.com)](https://github.com)
[![MIT License](https://shields.io)](LICENSE)

Lightweight command-line tool built with **Rust** for sorting messy folders by file extension.

## Key Capabilities

- **Automatic Grouping:** Organizes files into `Images`, `Documents`, `Archives`, `Videos`, `Music`, `Installers`, `Code`, and `Other`.
- **Collision Protection:** Keeps existing files safe by adding numeric suffixes (`_1`, `_2`) instead of overwriting.
- **Simulation Mode:** Lets you inspect planned file moves using `--dry-run` before touching disk contents.
- **Multi-OS Support:** Runs natively on Windows, Linux, and macOS.

## Setup

### Binary Downloads
Grab the compiled executable for your platform on the [GitHub Releases](https://github.com) tab.

### Cargo Installation
```bash
cargo install --git https://github.com
```

## Quick Start

```bash
tidy-rs [FLAGS] [TARGET_PATH]
```

### Flags
- `-d, --dry-run` — Simulate sorting without moving files
- `-i, --include-code` — Include programming and config files
- `-h, --help` — Display help text
- `-V, --version` — Display current version

### Sample Commands
```bash
# Sort files in the active directory
tidy-rs

# Test sorting on Downloads without making changes
tidy-rs ~/Downloads --dry-run

# Sort a directory including code files
tidy-rs ./projects --include-code
```

## License

Available under the [MIT License](LICENSE).
