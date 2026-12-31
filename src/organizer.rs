use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum Category {
    Images,
    Documents,
    Archives,
    Videos,
    Music,
    Installers,
    Code,
    Other,
}

impl Category {
    pub fn from_extension(ext: Option<&str>) -> Self {
        match ext.map(|e| e.to_lowercase()).as_deref() {
            Some("jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "bmp" | "ico") => Self::Images,
            Some("pdf" | "doc" | "docx" | "txt" | "xlsx" | "csv" | "md" | "pptx") => Self::Documents,
            Some("zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "zst") => Self::Archives,
            Some("mp4" | "mkv" | "avi" | "mov" | "webm" | "flv") => Self::Videos,
            Some("mp3" | "wav" | "flac" | "ogg" | "aac" | "m4a") => Self::Music,
            Some("exe" | "msi" | "deb" | "rpm" | "dmg" | "pkg" | "appimage") => Self::Installers,
            Some("rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "go" | "java" | "json" | "toml" | "yaml") => Self::Code,
            _ => Self::Other,
        }
    }

    pub fn folder_name(&self) -> &'static str {
        match self {
            Self::Images => "Images",
            Self::Documents => "Documents",
            Self::Archives => "Archives",
            Self::Videos => "Videos",
            Self::Music => "Music",
            Self::Installers => "Installers",
            Self::Code => "Code",
            Self::Other => "Other",
        }
    }
}

pub struct OrganizeStats {
    pub moved: usize,
    pub skipped: usize,
    pub errors: usize,
}

pub fn organize_directory(target_dir: &Path, dry_run: bool, include_code: bool) -> io::Result<OrganizeStats> {
    let mut stats = OrganizeStats {
        moved: 0,
        skipped: 0,
        errors: 0,
    };

    for entry in fs::read_dir(target_dir)? {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => {
                stats.errors += 1;
                continue;
            }
        };

        let path = entry.path();

        if path.is_dir() || is_ignored(&path) {
            stats.skipped += 1;
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str());
        let category = Category::from_extension(ext);

        if category == Category::Code && !include_code {
            stats.skipped += 1;
            continue;
        }

        let category_dir = target_dir.join(category.folder_name());

        if let Some(dest) = get_unique_path(&category_dir, &path) {
            if dry_run {
                println!("[DRY-RUN] {:?} -> {:?}", path.file_name().unwrap(), dest);
                stats.moved += 1;
            } else {
                if let Err(e) = fs::create_dir_all(&category_dir) {
                    eprintln!("Error creating directory {:?}: {}", category_dir, e);
                    stats.errors += 1;
                    continue;
                }

                match fs::rename(&path, &dest) {
                    Ok(_) => {
                        println!("Moved: {:?} -> {:?}", path.file_name().unwrap(), dest);
                        stats.moved += 1;
                    }
                    Err(e) => {
                        eprintln!("Error moving {:?}: {}", path.file_name().unwrap(), e);
                        stats.errors += 1;
                    }
                }
            }
        }
    }

    Ok(stats)
}

fn is_ignored(path: &Path) -> bool {
    match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => {
            name.starts_with('.')
                || matches!(
                    name,
                    "Cargo.toml" | "Cargo.lock" | "tidy-rs" | "tidy-rs.exe" | "LICENSE" | "README.md"
                )
        }
        None => true,
    }
}

pub fn get_unique_path(target_dir: &Path, source_path: &Path) -> Option<PathBuf> {
    let file_name = source_path.file_name()?;
    let mut dest = target_dir.join(file_name);

    if !dest.exists() {
        return Some(dest);
    }

    let stem = source_path.file_stem()?.to_str()?;
    let ext = source_path.extension().and_then(|e| e.to_str());

    let mut counter = 1;
    loop {
        let new_name = match ext {
            Some(e) => format!("{}_{}.{}", stem, counter, e),
            None => format!("{}_{}", stem, counter),
        };
        dest = target_dir.join(new_name);
        if !dest.exists() {
            return Some(dest);
        }
        counter += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_detection() {
        assert_eq!(Category::from_extension(Some("jpg")), Category::Images);
        assert_eq!(Category::from_extension(Some("PNG")), Category::Images);
        assert_eq!(Category::from_extension(Some("pdf")), Category::Documents);
        assert_eq!(Category::from_extension(Some("TAR")), Category::Archives);
        assert_eq!(Category::from_extension(Some("rs")), Category::Code);
        assert_eq!(Category::from_extension(Some("unknown")), Category::Other);
        assert_eq!(Category::from_extension(None), Category::Other);
    }

    #[test]
    fn test_ignored_files() {
        assert!(is_ignored(Path::new(".gitignore")));
        assert!(is_ignored(Path::new("tidy-rs.exe")));
        assert!(is_ignored(Path::new("Cargo.toml")));
        assert!(!is_ignored(Path::new("photo.jpg")));
    }
}
