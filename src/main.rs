use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Usage: tidy-rs [DIRECTORY] [OPTIONS]");
        println!("\nOptions:");
        println!("  --dry-run    Preview changes without moving any files");
        println!("  -h, --help   Show this help message");
        return;
    }

    let dry_run = args.iter().any(|a| a == "--dry-run");
    let target_dir = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    if dry_run {
        println!("🔍 Running tidy-rs in DRY-RUN mode (no files will be moved)...");
    } else {
        println!("🧹 Running tidy-rs in {:?}...", target_dir);
    }

    let entries = match fs::read_dir(&target_dir) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Failed to read directory {:?}: {}", target_dir, e);
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();

        // Skip directories
        if path.is_dir() {
            continue;
        }

        // Skip system files and the executable itself
        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
            if file_name == "Cargo.toml"
                || file_name == "Cargo.lock"
                || file_name == "tidy-rs.exe"
                || file_name == "tidy-rs"
                || file_name.starts_with('.')
            {
                continue;
            }
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase());

        let folder_name = match ext.as_deref() {
            Some("jpg") | Some("jpeg") | Some("png") | Some("gif") | Some("webp") | Some("svg") => "Images",
            Some("pdf") | Some("doc") | Some("docx") | Some("txt") | Some("xlsx") | Some("csv") => "Documents",
            Some("zip") | Some("rar") | Some("7z") | Some("tar") | Some("gz") => "Archives",
            Some("mp4") | Some("mkv") | Some("avi") | Some("mov") | Some("webm") => "Videos",
            Some("mp3") | Some("wav") | Some("flac") | Some("ogg") => "Music",
            Some("exe") | Some("msi") | Some("deb") | Some("dmg") => "Installers",
            _ => "Other",
        };

        let category_dir = target_dir.join(folder_name);

        if let Some(dest) = get_unique_path(&category_dir, &path) {
            if dry_run {
                println!(
                    "[DRY-RUN] Would move: {:?} -> {:?}",
                    path.file_name().unwrap(),
                    dest
                );
            } else {
                if let Err(e) = fs::create_dir_all(&category_dir) {
                    eprintln!("Failed to create directory {:?}: {}", category_dir, e);
                    continue;
                }

                match fs::rename(&path, &dest) {
                    Ok(_) => println!("Moved: {:?} -> {:?}", path.file_name().unwrap(), dest),
                    Err(e) => eprintln!("Failed to move {:?}: {}", path.file_name().unwrap(), e),
                }
            }
        }
    }

    println!("✅ Done!");
}

/// Returns a non-conflicting path, adding _1, _2, etc. if the file already exists
fn get_unique_path(target_dir: &Path, source_path: &Path) -> Option<PathBuf> {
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
