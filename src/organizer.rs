use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Images, Documents, Archives, Videos, Music, Installers, Code, Fonts, Ebooks,
    Design, ThreeD, Data, DiskImages, Other,
}

impl Category {
    pub fn from_extension(extension: Option<&str>) -> Self {
        let extension = extension.unwrap_or_default().to_ascii_lowercase();
        match extension.as_str() {
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "ico"
            | "heic" | "heif" | "avif" | "svg" | "raw" | "cr2" | "nef" | "arw" => Self::Images,
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "markdown" | "tex"
            | "xls" | "xlsx" | "ods" | "csv" | "tsv" | "ppt" | "pptx" | "odp" | "pages"
            | "numbers" | "key" => Self::Documents,
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "zst" | "tgz" | "tbz"
            | "tbz2" | "txz" | "lz" | "lzma" | "lz4" | "br" | "cab" => Self::Archives,
            "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" | "m4v" | "mpg" | "mpeg"
            | "3gp" | "wmv" | "mts" | "m2ts" | "vob" | "ogv" => Self::Videos,
            "mp3" | "wav" | "flac" | "ogg" | "opus" | "aac" | "m4a" | "wma" | "aiff"
            | "aif" | "mid" | "midi" | "alac" | "ape" => Self::Music,
            "exe" | "msi" | "msix" | "appx" | "deb" | "rpm" | "dmg" | "pkg" | "appimage"
            | "apk" | "aab" => Self::Installers,
            "rs" | "py" | "pyw" | "pyi" | "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx"
            | "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "cs" | "go" | "rb"
            | "php" | "swift" | "kt" | "kts" | "scala" | "sc" | "pl" | "lua" | "r"
            | "jl" | "ex" | "exs" | "erl" | "hrl" | "hs" | "lhs" | "elm" | "dart"
            | "vue" | "svelte" | "html" | "htm" | "css" | "scss" | "sass" | "less"
            | "sql" | "sh" | "bash" | "zsh" | "fish" | "ps1" | "psm1" | "bat" | "cmd"
            | "toml" | "yaml" | "yml" | "json" | "jsonc" | "xml" | "xsd" | "graphql"
            | "gql" | "proto" | "tf" | "hcl" | "ini" | "cfg" | "conf" | "properties"
            | "gradle" | "cmake" | "mk" => Self::Code,
            "ttf" | "otf" | "woff" | "woff2" | "eot" => Self::Fonts,
            "epub" | "mobi" | "azw" | "azw3" | "djvu" | "djv" | "fb2" => Self::Ebooks,
            "psd" | "ai" | "eps" | "indd" | "xd" | "sketch" | "fig" | "afdesign"
            | "afphoto" | "ase" | "aseprite" => Self::Design,
            "blend" | "fbx" | "obj" | "stl" | "gltf" | "glb" | "dae" | "3ds" | "ma"
            | "mb" | "usd" | "usdz" => Self::ThreeD,
            "db" | "sqlite" | "sqlite3" | "mdb" | "accdb" | "parquet" | "feather"
            | "arrow" | "avro" | "orc" => Self::Data,
            "iso" | "img" | "bin" | "cue" | "vhd" | "vhdx" | "vmdk" | "qcow2" => Self::DiskImages,
            _ => Self::Other,
        }
    }

    pub fn folder_name(self) -> &'static str {
        match self {
            Self::Images => "Images",
            Self::Documents => "Documents",
            Self::Archives => "Archives",
            Self::Videos => "Videos",
            Self::Music => "Music",
            Self::Installers => "Installers",
            Self::Code => "Code",
            Self::Fonts => "Fonts",
            Self::Ebooks => "Ebooks",
            Self::Design => "Design",
            Self::ThreeD => "3D",
            Self::Data => "Data",
            Self::DiskImages => "Disk Images",
            Self::Other => "Other",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OrganizeOptions {
    /// Actually move files. When false, only build a preview.
    pub apply: bool,
    /// Walk into child directories without following symbolic links.
    pub recursive: bool,
    /// Include programming and configuration files.
    pub include_code: bool,
    /// Include dotfiles and hidden directories, except protected metadata.
    pub include_hidden: bool,
    /// Maximum child-directory depth. None means unlimited.
    pub max_depth: Option<usize>,
}

impl Default for OrganizeOptions {
    fn default() -> Self {
        Self {
            apply: false,
            recursive: false,
            include_code: false,
            include_hidden: false,
            max_depth: None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MoveRecord {
    pub source: String,
    pub destination: String,
    pub category: String,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct OperationError {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct OrganizeReport {
    pub directory: String,
    pub mode: String,
    pub directories_visited: usize,
    pub files_scanned: usize,
    pub files_planned: usize,
    pub files_moved: usize,
    pub files_skipped: usize,
    pub bytes_planned: u64,
    pub bytes_moved: u64,
    pub categories: BTreeMap<String, usize>,
    pub moves: Vec<MoveRecord>,
    pub errors: Vec<OperationError>,
}

impl OrganizeReport {
    fn new(directory: &Path, apply: bool) -> Self {
        Self {
            directory: directory.to_string_lossy().into_owned(),
            mode: if apply { "apply" } else { "dry-run" }.to_owned(),
            directories_visited: 0,
            files_scanned: 0,
            files_planned: 0,
            files_moved: 0,
            files_skipped: 0,
            bytes_planned: 0,
            bytes_moved: 0,
            categories: BTreeMap::new(),
            moves: Vec::new(),
            errors: Vec::new(),
        }
    }
}

#[derive(Debug)]
struct Candidate {
    source: PathBuf,
    category: Category,
    size_bytes: u64,
}

/// Scan a directory and either preview or perform a safe file organization pass.
/// Files are moved only when the apply option is enabled.
pub fn organize_directory(
    target_dir: &Path,
    options: OrganizeOptions,
) -> io::Result<OrganizeReport> {
    let metadata = fs::symlink_metadata(target_dir)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is not a real directory", target_dir.display()),
        ));
    }

    let root = fs::canonicalize(target_dir)?;
    let mut report = OrganizeReport::new(&root, options.apply);
    let mut candidates = Vec::new();
    scan_directory(&root, 0, options, &mut report, &mut candidates, true)?;

    for candidate in candidates {
        let destination_dir = candidate
            .source
            .parent()
            .unwrap_or(&root)
            .join(candidate.category.folder_name());

        if let Err(error) = validate_destination_directory(&destination_dir) {
            report.errors.push(OperationError {
                path: destination_dir.to_string_lossy().into_owned(),
                message: format!("unsafe destination directory: {error}"),
            });
            continue;
        }

        report.files_planned += 1;
        report.bytes_planned = report.bytes_planned.saturating_add(candidate.size_bytes);
        *report
            .categories
            .entry(candidate.category.folder_name().to_owned())
            .or_insert(0) += 1;

        if !options.apply {
            let destination = get_unique_path(&destination_dir, &candidate.source)?;
            report.moves.push(MoveRecord {
                source: candidate.source.to_string_lossy().into_owned(),
                destination: destination.to_string_lossy().into_owned(),
                category: candidate.category.folder_name().to_owned(),
                size_bytes: candidate.size_bytes,
            });
            continue;
        }

        if let Err(error) = ensure_destination_directory(&destination_dir) {
            report.errors.push(OperationError {
                path: destination_dir.to_string_lossy().into_owned(),
                message: format!("could not safely prepare destination directory: {error}"),
            });
            continue;
        }

        match move_file_without_overwrite(&candidate.source, &destination_dir) {
            Ok(destination) => {
                report.files_moved += 1;
                report.bytes_moved = report.bytes_moved.saturating_add(candidate.size_bytes);
                report.moves.push(MoveRecord {
                    source: candidate.source.to_string_lossy().into_owned(),
                    destination: destination.to_string_lossy().into_owned(),
                    category: candidate.category.folder_name().to_owned(),
                    size_bytes: candidate.size_bytes,
                });
            }
            Err(error) => report.errors.push(OperationError {
                path: candidate.source.to_string_lossy().into_owned(),
                message: format!("could not move file: {error}"),
            }),
        }
    }

    Ok(report)
}

fn scan_directory(
    directory: &Path,
    depth: usize,
    options: OrganizeOptions,
    report: &mut OrganizeReport,
    candidates: &mut Vec<Candidate>,
    is_root: bool,
) -> io::Result<()> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if is_root => return Err(error),
        Err(error) => {
            report.errors.push(OperationError {
                path: directory.to_string_lossy().into_owned(),
                message: format!("could not read directory: {error}"),
            });
            return Ok(());
        }
    };

    report.directories_visited += 1;

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                report.errors.push(OperationError {
                    path: directory.to_string_lossy().into_owned(),
                    message: format!("could not read a directory entry: {error}"),
                });
                continue;
            }
        };

        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                report.errors.push(OperationError {
                    path: path.to_string_lossy().into_owned(),
                    message: format!("could not inspect entry: {error}"),
                });
                continue;
            }
        };

        // Never follow symlinks. This also prevents recursive traversal from escaping the root.
        if file_type.is_symlink() {
            report.files_skipped += 1;
            continue;
        }

        if file_type.is_dir() {
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };

            if is_always_ignored_directory(name)
                || (!options.include_hidden && name.starts_with('.'))
                || is_category_directory(name)
            {
                continue;
            }

            let max_depth = options.max_depth.unwrap_or(usize::MAX);
            if options.recursive && depth < max_depth {
                scan_directory(&path, depth + 1, options, report, candidates, false)?;
            }
            continue;
        }

        if !file_type.is_file() {
            report.files_skipped += 1;
            continue;
        }

        report.files_scanned += 1;
        let Some(file_name) = path.file_name().and_then(|value| value.to_str()) else {
            report.files_skipped += 1;
            continue;
        };

        if is_protected_file(file_name)
            || (!options.include_hidden && file_name.starts_with('.'))
        {
            report.files_skipped += 1;
            continue;
        }

        let category = Category::from_extension(path.extension().and_then(|value| value.to_str()));
        if category == Category::Code && !options.include_code {
            report.files_skipped += 1;
            continue;
        }

        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                report.errors.push(OperationError {
                    path: path.to_string_lossy().into_owned(),
                    message: format!("could not read file metadata: {error}"),
                });
                continue;
            }
        };

        candidates.push(Candidate {
            source: path,
            category,
            size_bytes: metadata.len(),
        });
    }

    Ok(())
}

fn is_always_ignored_directory(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        ".git"
            | ".hg"
            | ".svn"
            | ".trash"
            | "node_modules"
            | "target"
            | "$recycle.bin"
            | "system volume information"
    )
}

fn is_category_directory(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "images"
            | "documents"
            | "archives"
            | "videos"
            | "music"
            | "installers"
            | "code"
            | "fonts"
            | "ebooks"
            | "design"
            | "3d"
            | "data"
            | "disk images"
            | "other"
    )
}

fn is_protected_file(file_name: &str) -> bool {
    let name = file_name.to_ascii_lowercase();
    if name == ".env" || name.starts_with(".env.") {
        return true;
    }

    matches!(
        name.as_str(),
        "cargo.toml"
            | "cargo.lock"
            | "license"
            | "license.txt"
            | "license.md"
            | "copying"
            | "notice"
            | "readme"
            | "authors"
            | "contributing.md"
            | "security.md"
            | "package.json"
            | "package-lock.json"
            | "pnpm-lock.yaml"
            | "yarn.lock"
            | "bun.lock"
            | "bun.lockb"
            | "pyproject.toml"
            | "requirements.txt"
            | "go.mod"
            | "go.sum"
            | "composer.json"
            | "composer.lock"
            | "gemfile"
            | "gemfile.lock"
            | "makefile"
            | "dockerfile"
            | "desktop.ini"
            | "thumbs.db"
            | ".ds_store"
            | ".gitignore"
            | ".gitattributes"
            | ".gitmodules"
            | ".editorconfig"
            | ".dockerignore"
            | ".npmrc"
            | ".yarnrc"
            | ".clang-format"
            | ".clang-tidy"
            | ".prettierrc"
            | ".eslintrc"
    ) || name.starts_with("readme.")
        || name.starts_with("license.")
        || name.starts_with("copying.")
        || name.starts_with("notice.")
}

fn validate_destination_directory(destination_dir: &Path) -> io::Result<()> {
    match fs::symlink_metadata(destination_dir) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "destination exists but is not a real directory",
            ))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn ensure_destination_directory(destination_dir: &Path) -> io::Result<()> {
    validate_destination_directory(destination_dir)?;

    match fs::create_dir(destination_dir) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            validate_destination_directory(destination_dir)
        }
        Err(error) => Err(error),
    }
}

fn move_file_without_overwrite(source: &Path, destination_dir: &Path) -> io::Result<PathBuf> {
    loop {
        let destination = get_unique_path(destination_dir, source)?;
        match fs::hard_link(source, &destination) {
            Ok(()) => {
                if let Err(error) = fs::remove_file(source) {
                    let _ = fs::remove_file(&destination);
                    return Err(error);
                }
                return Ok(destination);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) => match copy_file_exclusive(source, &destination) {
                Ok(()) => return Ok(destination),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            },
        }
    }
}

fn copy_file_exclusive(source: &Path, destination: &Path) -> io::Result<()> {
    let metadata = fs::metadata(source)?;
    let mut input = File::open(source)?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;

    let copy_result = io::copy(&mut input, &mut output)
        .and_then(|_| output.flush())
        .and_then(|_| output.sync_all());

    if let Err(error) = copy_result {
        drop(output);
        let _ = fs::remove_file(destination);
        return Err(error);
    }

    drop(output);
    if let Err(error) = fs::set_permissions(destination, metadata.permissions()) {
        let _ = fs::remove_file(destination);
        return Err(error);
    }

    if let Err(error) = fs::remove_file(source) {
        let _ = fs::remove_file(destination);
        return Err(error);
    }

    Ok(())
}

/// Return an unused destination path without creating it.
pub fn get_unique_path(target_dir: &Path, source_path: &Path) -> io::Result<PathBuf> {
    let file_name = source_path.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "source path has no file name")
    })?;
    let initial = target_dir.join(file_name);

    if !initial.exists() {
        return Ok(initial);
    }

    let stem = source_path.file_stem().unwrap_or(file_name);
    let extension = source_path.extension();
    let mut counter = 1_u64;

    loop {
        let mut name = stem.to_os_string();
        name.push(format!("_{counter}"));
        if let Some(extension) = extension {
            name.push(".");
            name.push(extension);
        }

        let candidate = target_dir.join(name);
        if !candidate.exists() {
            return Ok(candidate);
        }

        counter = counter.checked_add(1).ok_or_else(|| {
            io::Error::other("could not find an unused file name")
        })?;
    }
}

#[cfg(test)]
mod tests {
    use super::{get_unique_path, organize_directory, Category, OrganizeOptions};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn detects_common_file_types_case_insensitively() {
        assert_eq!(Category::from_extension(Some("JPG")), Category::Images);
        assert_eq!(Category::from_extension(Some("pdf")), Category::Documents);
        assert_eq!(Category::from_extension(Some("gz")), Category::Archives);
        assert_eq!(Category::from_extension(Some("7Z")), Category::Archives);
        assert_eq!(Category::from_extension(Some("mp4")), Category::Videos);
        assert_eq!(Category::from_extension(Some("flac")), Category::Music);
        assert_eq!(Category::from_extension(Some("msix")), Category::Installers);
        assert_eq!(Category::from_extension(Some("rs")), Category::Code);
        assert_eq!(Category::from_extension(Some("woff2")), Category::Fonts);
        assert_eq!(Category::from_extension(Some("epub")), Category::Ebooks);
        assert_eq!(Category::from_extension(Some("blend")), Category::ThreeD);
        assert_eq!(Category::from_extension(Some("sqlite3")), Category::Data);
        assert_eq!(Category::from_extension(Some("iso")), Category::DiskImages);
        assert_eq!(Category::from_extension(None), Category::Other);
    }

    #[test]
    fn preview_does_not_change_the_filesystem() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("photo.jpg");
        fs::write(&source, b"image").unwrap();
        let report = organize_directory(temp.path(), OrganizeOptions::default()).unwrap();

        assert_eq!(report.files_planned, 1);
        assert_eq!(report.files_moved, 0);
        assert!(source.exists());
        assert!(!temp.path().join("Images").exists());
    }

    #[test]
    fn apply_preserves_existing_files_and_adds_a_suffix() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("photo.jpg");
        let images = temp.path().join("Images");
        fs::create_dir_all(&images).unwrap();
        fs::write(&source, b"new image").unwrap();
        fs::write(images.join("photo.jpg"), b"existing image").unwrap();

        let options = OrganizeOptions {
            apply: true,
            ..OrganizeOptions::default()
        };
        let report = organize_directory(temp.path(), options).unwrap();

        assert_eq!(report.files_moved, 1);
        assert_eq!(fs::read(images.join("photo.jpg")).unwrap(), b"existing image");
        assert_eq!(fs::read(images.join("photo_1.jpg")).unwrap(), b"new image");
        assert!(!source.exists());
    }

    #[test]
    fn recursive_mode_keeps_files_within_their_original_subdirectory() {
        let temp = tempdir().unwrap();
        let nested = temp.path().join("Trips");
        fs::create_dir_all(&nested).unwrap();
        let source = nested.join("clip.mp4");
        fs::write(&source, b"video").unwrap();

        let options = OrganizeOptions {
            apply: true,
            recursive: true,
            ..OrganizeOptions::default()
        };
        let report = organize_directory(temp.path(), options).unwrap();

        assert_eq!(report.files_moved, 1);
        assert!(nested.join("Videos").join("clip.mp4").exists());
        assert!(!source.exists());
    }

    #[test]
    fn code_and_hidden_files_are_skipped_by_default() {
        let temp = tempdir().unwrap();
        let code = temp.path().join("main.rs");
        let hidden = temp.path().join(".private.txt");
        fs::write(&code, b"fn main() {}").unwrap();
        fs::write(&hidden, b"private").unwrap();

        let report = organize_directory(temp.path(), OrganizeOptions::default()).unwrap();

        assert_eq!(report.files_planned, 0);
        assert_eq!(report.files_skipped, 2);
        assert!(code.exists());
        assert!(hidden.exists());
    }

    #[test]
    fn include_flags_allow_code_and_hidden_files_but_not_protected_secrets() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("main.rs"), b"fn main() {}").unwrap();
        fs::write(temp.path().join(".notes.txt"), b"notes").unwrap();
        fs::write(temp.path().join(".env"), b"SECRET=value").unwrap();

        let options = OrganizeOptions {
            include_code: true,
            include_hidden: true,
            ..OrganizeOptions::default()
        };
        let report = organize_directory(temp.path(), options).unwrap();

        assert_eq!(report.files_planned, 2);
        assert_eq!(report.files_skipped, 1);
    }

    #[test]
    fn protected_project_metadata_is_never_moved() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("README.md"), b"readme").unwrap();
        fs::write(temp.path().join("Cargo.toml"), b"[package]").unwrap();
        fs::write(temp.path().join(".env.production"), b"SECRET=value").unwrap();

        let options = OrganizeOptions {
            include_code: true,
            include_hidden: true,
            ..OrganizeOptions::default()
        };
        let report = organize_directory(temp.path(), options).unwrap();

        assert_eq!(report.files_planned, 0);
        assert_eq!(report.files_skipped, 3);
    }

    #[test]
    fn unique_paths_keep_the_original_extension() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("archive.tar.gz");
        let destination = temp.path().join("Archives");
        fs::create_dir_all(&destination).unwrap();
        fs::write(destination.join("archive.tar.gz"), b"existing").unwrap();

        let unique = get_unique_path(&destination, &source).unwrap();
        assert_eq!(unique.file_name().unwrap().to_string_lossy(), "archive.tar_1.gz");
    }

    #[cfg(unix)]
    #[test]
    fn category_directory_symlinks_are_rejected() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        let outside = temp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(temp.path().join("photo.jpg"), b"image").unwrap();
        symlink(&outside, temp.path().join("Images")).unwrap();

        let options = OrganizeOptions {
            apply: true,
            ..OrganizeOptions::default()
        };
        let report = organize_directory(temp.path(), options).unwrap();

        assert_eq!(report.files_moved, 0);
        assert_eq!(report.errors.len(), 1);
        assert!(temp.path().join("photo.jpg").exists());
        assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_not_followed_or_moved() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        let outside = temp.path().join("outside.txt");
        let link = temp.path().join("linked.txt");
        fs::write(&outside, b"outside").unwrap();
        symlink(&outside, &link).unwrap();

        let report = organize_directory(temp.path(), OrganizeOptions::default()).unwrap();

        assert_eq!(report.files_planned, 0);
        assert_eq!(report.files_skipped, 1);
        assert!(link.exists());
        assert!(outside.exists());
    }
}
