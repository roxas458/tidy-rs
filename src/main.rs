use std::fs;
use std::path::Path;

fn main() {
    println!("🧹 Запускаю tidy-rs...");

    // Читаем текущую папку
    let entries = match fs::read_dir(".") {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Ошибка чтения папки: {}", e);
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();

        // Пропускаем папки и системные файлы Rust/Git
        if path.is_dir() {
            continue;
        }

        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
            if file_name == "Cargo.toml" || file_name == "Cargo.lock" || file_name.starts_with('.') {
                continue;
            }
        }

        // Определяем папку назначения по расширению
        let folder_name = match path.extension().and_then(|ext| ext.to_str()) {
            Some("jpg") | Some("jpeg") | Some("png") | Some("gif") | Some("webp") => "Images",
            Some("pdf") | Some("doc") | Some("docx") | Some("txt") | Some("xlsx") => "Documents",
            Some("zip") | Some("rar") | Some("7z") | Some("tar") | Some("gz") => "Archives",
            Some("mp4") | Some("mkv") | Some("avi") | Some("mov") => "Videos",
            Some("mp3") | Some("wav") | Some("flac") => "Music",
            _ => "Other",
        };

        // Создаём папку, если её ещё нет
        if let Err(e) = fs::create_dir_all(folder_name) {
            eprintln!("Не удалось создать папку {}: {}", folder_name, e);
            continue;
        }

        // Перемещаем файл
        if let Some(file_name) = path.file_name() {
            let dest = Path::new(folder_name).join(file_name);
            match fs::rename(&path, &dest) {
                Ok(_) => println!("Перемещён: {:?} -> {}/", file_name, folder_name),
                Err(e) => eprintln!("Ошибка перемещения {:?}: {}", file_name, e),
            }
        }
    }

    println!("✅ Сортировка завершена!");
}
