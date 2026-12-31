# 🧹 tidy-rs

A fast and minimalist CLI utility written in **Rust** to automatically organize files into folders based on their extensions.

## ✨ Features
- Scans the current or specified directory
- Automatically sorts files into categories (`Images`, `Documents`, `Archives`, `Videos`, `Music`, `Installers`, `Other`)
- Case-insensitive extension matching (`.JPG` and `.jpg` are treated the same)
- Safe file renaming (`_1`, `_2`, etc.) to prevent overwriting duplicates
- Supports `--dry-run` mode to preview changes safely

## 🚀 Download & Usage
1. Go to the **Actions** tab in this repository.
2. Open the latest successful **Build Release** workflow run.
3. Download the `tidy-rs-windows` archive under the **Artifacts** section.
4. Extract `tidy-rs.exe` and run it directly or via terminal:

```bash
# Organize the current folder
tidy-rs.exe

# Organize a specific folder
tidy-rs.exe "C:\Users\YourName\Downloads"

# Preview changes without moving files
tidy-rs.exe --dry-run
```

## 📝 Roadmap
- [x] Repository setup and basic project structure
- [x] File sorting by extension
- [x] Command-line arguments (specify target directory, `--dry-run` mode)
- [x] Safe file renaming to prevent overwriting duplicates

## 📄 License
This project is licensed under the [MIT License](LICENSE).
