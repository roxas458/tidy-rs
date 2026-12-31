# tidy-rs

**tidy-rs** is a lightweight, cross-platform command-line file organizer written in Rust. It sorts files by type while keeping your existing files safe.

## Highlights

- **Safe by default:** the first run is a preview. Files are only moved when you pass `--apply`.
- **Collision protection:** existing files are never intentionally overwritten. New files receive a numeric suffix such as `photo_1.jpg`.
- **Recursive mode:** optionally organize nested folders without flattening their structure.
- **Hidden-file protection:** dotfiles are ignored by default; sensitive `.env` files and project metadata stay protected even when hidden files are included.
- **Symbolic-link safety:** symbolic links are skipped and are never followed during recursive scans.
- **Useful reports:** readable terminal output or machine-readable JSON.
- **Small native binary:** no runtime or background service is required.

## Installation

### Build from source

Install the stable Rust toolchain, then run:

    cargo install --git https://github.com/roxas458/tidy-rs

### Prebuilt binaries

Open the repository's **Releases** page and download the binary matching your platform. Release binaries are published through the manual GitHub Actions workflow when a version tag is selected.

## Quick start

Preview the current directory:

    tidy-rs

Preview a Downloads folder:

    tidy-rs "$HOME/Downloads"

Move files after checking the preview:

    tidy-rs "$HOME/Downloads" --apply

Organize nested folders without flattening them:

    tidy-rs "$HOME/Downloads" --recursive --apply

Include source code and hidden files:

    tidy-rs "$HOME/Downloads" --include-code --include-hidden

Get a JSON report:

    tidy-rs "$HOME/Downloads" --json

## File categories

| Folder | Common extensions |
| --- | --- |
| Images | jpg, jpeg, png, gif, webp, bmp, tiff, svg, heic, avif, raw |
| Documents | pdf, docx, odt, rtf, txt, md, xlsx, csv, pptx |
| Archives | zip, rar, 7z, tar, gz, bz2, xz, zst, cab |
| Videos | mp4, mkv, avi, mov, webm, m4v, mpg, wmv |
| Music | mp3, wav, flac, ogg, opus, aac, m4a, midi |
| Installers | exe, msi, msix, deb, rpm, dmg, pkg, appimage, apk |
| Code | rs, py, js, ts, c, cpp, go, java, html, css, json, yaml, toml |
| Fonts | ttf, otf, woff, woff2 |
| Ebooks | epub, mobi, azw3, djvu, fb2 |
| Design | psd, ai, eps, indd, sketch, fig, aseprite |
| 3D | blend, fbx, obj, stl, gltf, glb, usd |
| Data | db, sqlite, parquet, feather, avro, orc |
| Disk Images | iso, img, cue, vhd, vhdx, vmdk |
| Other | Files with unrecognized extensions |

The **Code** category is skipped unless `--include-code` is provided. Files without a recognized extension are placed in **Other**.

## Command-line options

    tidy-rs [OPTIONS] [DIRECTORY]

| Option | Description |
| --- | --- |
| `DIRECTORY` | Target folder; defaults to the current directory |
| `-d, --dry-run` | Explicitly request preview mode (the default) |
| `--apply` | Actually move files |
| `-r, --recursive` | Also scan child directories; files stay in their original subfolders |
| `-i, --include-code` | Include source code and configuration files |
| `--include-hidden` | Include hidden files and directories, except protected metadata and `.env` files |
| `--max-depth DEPTH` | Limit recursive traversal depth; requires `--recursive` |
| `--json` | Print a structured JSON report |
| `-q, --quiet` | Suppress individual move lines |
| `-h, --help` | Show help |
| `-V, --version` | Show version |

A depth of `0` scans only the selected directory. A depth of `1` also scans its immediate child directories.

## Safety behavior

1. **Preview first.** Without `--apply`, tidy-rs does not create category folders or move files.
2. **No overwrite.** If a destination filename already exists, tidy-rs chooses another name. On filesystems that support hard links it uses an atomic no-overwrite operation; otherwise it falls back to an exclusive copy before deleting the source.
3. **No symlink traversal.** Symbolic links and special filesystem entries are skipped.
4. **No flattening.** Recursive mode creates category folders inside each source directory.
5. **Protected content.** Version-control directories, build output, package manifests, README/license files, common OS metadata, and `.env` files are left untouched.
6. **Partial failures are reported.** A file that cannot be moved is reported as an error; other eligible files can still be processed.

As with any file operation, keep backups of important data. Review the preview before using `--apply`.

## Development

Run the test suite:

    cargo test --all-targets

Check formatting:

    cargo fmt --all -- --check

Run Clippy:

    cargo clippy --all-targets -- -D warnings

The GitHub Actions workflow is **manual-only**. It runs checks and creates Windows x64, Linux x64, and macOS ARM64 binaries when manually dispatched. To publish a GitHub Release, dispatch the workflow from a version tag (for example `v0.2.0`) and enable the `publish_release` input.

## License

MIT. See [LICENSE](LICENSE).
