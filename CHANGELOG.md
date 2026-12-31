# Changelog

All notable changes to tidy-rs are documented here.

## [0.2.0] - 2026-12-31

### Added
- Safe preview mode as the default; file moves now require the explicit `--apply` flag.
- Recursive organization that keeps files in their original subdirectories.
- Maximum recursive depth control through `--max-depth`.
- Hidden-file inclusion option with protected handling for environment files and project metadata.
- JSON reports with file counts, byte totals, planned moves, categories, and errors.
- Expanded file-type detection for fonts, ebooks, design assets, 3D assets, datasets, and disk images.
- Collision-safe moves using no-overwrite hard links, with an exclusive-copy fallback.
- Tests for preview safety, collisions, recursive behavior, hidden files, protected files, and symbolic links.
- Corrected the Unix symlink test fixture so its target is genuinely outside the scanned directory.

### Changed
- Reworked command-line help and terminal summaries.
- Improved recursive scanning and error reporting.
- Changed CI/release automation to manual dispatch only.

### Fixed
- Avoid following symbolic links during scanning.
- Preserve existing destination files when names collide.
- Keep project manifests and common metadata files out of sorting operations.

## [0.1.0]

- Initial minimal command-line file organizer.
