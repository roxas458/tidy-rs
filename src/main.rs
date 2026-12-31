mod organizer;

use clap::Parser;
use organizer::{organize_directory, OrganizeOptions};
use std::path::PathBuf;
use std::process;

#[derive(Debug, Parser)]
#[command(
    name = "tidy-rs",
    version,
    about = "A safe, fast, cross-platform command-line file organizer written in Rust",
    long_about = "Organize files into predictable categories. Preview mode is the default; pass --apply to move files."
)]
struct Cli {
    /// Directory to organize (defaults to the current directory)
    #[arg(value_name = "DIRECTORY", default_value = ".")]
    directory: PathBuf,

    /// Preview planned moves (this is already the default)
    #[arg(short, long, conflicts_with = "apply")]
    dry_run: bool,

    /// Actually move files. Without this option, no files are changed.
    #[arg(long, conflicts_with = "dry_run")]
    apply: bool,

    /// Also scan child directories, keeping each file beside its original directory
    #[arg(short, long)]
    recursive: bool,

    /// Include source code and configuration files
    #[arg(short, long)]
    include_code: bool,

    /// Include hidden files and directories (protected metadata and .env files remain ignored)
    #[arg(long)]
    include_hidden: bool,

    /// Maximum child-directory depth (requires --recursive; 0 means the selected directory only)
    #[arg(long, value_name = "DEPTH", requires = "recursive")]
    max_depth: Option<usize>,

    /// Print the complete report as JSON
    #[arg(long)]
    json: bool,

    /// Suppress individual move lines and print only the summary
    #[arg(short, long)]
    quiet: bool,
}

fn main() {
    let cli = Cli::parse();
    let options = OrganizeOptions {
        apply: cli.apply && !cli.dry_run,
        recursive: cli.recursive,
        include_code: cli.include_code,
        include_hidden: cli.include_hidden,
        max_depth: cli.max_depth,
    };

    let report = match organize_directory(&cli.directory, options) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("tidy-rs: {error}");
            process::exit(2);
        }
    };

    if cli.json {
        match serde_json::to_string_pretty(&report) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("tidy-rs: could not serialize report: {error}");
                process::exit(2);
            }
        }
    } else {
        if !cli.quiet {
            for item in &report.moves {
                let action = if cli.apply { "Moved" } else { "Planned" };
                println!("{action}: {} -> {}", item.source, item.destination);
            }
        }

        let mode = if cli.apply { "Applied" } else { "Preview" };
        println!(
            "{mode}: {} planned, {} moved, {} skipped, {} error(s), {} byte(s) moved.",
            report.files_planned,
            report.files_moved,
            report.files_skipped,
            report.errors.len(),
            report.bytes_moved
        );

        if !report.errors.is_empty() {
            eprintln!();
            for error in &report.errors {
                eprintln!("Error: {}: {}", error.path, error.message);
            }
        }
    }

    if !report.errors.is_empty() {
        process::exit(1);
    }
}
