# tidy-rs

Fast command-line file organizer written in **Rust**.

## Features
- Sorts files into folders (`Images`, `Documents`, `Archives`, `Videos`, `Music`, `Installers`, `Code`, `Other`).
- Prevents overwriting by adding `_1`, `_2` to duplicate names.
- Supports `--dry-run` to preview moves safely.

## Usage

```bash
tidy-rs [OPTIONS] [DIRECTORY]
```

### Options
- `-d, --dry-run` — Preview changes without moving files
- `-i, --include-code` — Include source code files
- `-h, --help` — Show help
- `-V, --version` — Show version

## License
MIT
