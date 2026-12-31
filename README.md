# tidy-rs

[![CI & Release](https://github.com)](https://github.com)
[![License: MIT](https://shields.io)](LICENSE)

A fast, zero-configuration CLI utility written in **Rust** to automatically organize files into categorized directories based on their extensions.

## Features

- **Smart Categorization:** Sorts files into `Images`, `Documents`, `Archives`, `Videos`, `Music`, `Installers`, `Code`, and `Other`.
- **Safe by Default:** Never overwrites existing files (automatically appends `_1`, `_2`, etc.) and ignores system files, hidden dotfiles, and source code unless explicitly requested.
- **Dry-Run Mode:** Preview file movements safely before modifying the filesystem.
- **Cross-Platform:** Native binaries available for Windows, Linux, and macOS.

## Installation

### Pre-built Binaries
Download the latest binary for your operating system from the [Releases](https://github.com) page.

### Build from Source
```bash
cargo install --git https://github.com
```

## Usage

```bash
tidy-rs [OPTIONS] [DIRECTORY]
```

### Options
- `-d, --dry-run` — Preview changes without moving any files
- `-i, --include-code` — Include source code and configuration files in sorting
- `-h, --help` — Print help information
- `-V, --version` — Print version information

### Examples
```bash
# Organize the current directory
tidy-rs

# Preview changes in the Downloads folder
tidy-rs ~/Downloads --dry-run

# Organize a folder including source code files
tidy-rs ./messy-folder --include-code
```

## License

This project is licensed under the [MIT License](LICENSE).
