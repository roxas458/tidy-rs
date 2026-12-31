mod organizer;

use clap::Parser;
use std::path::PathBuf;
use std::process;

#[derive(Parser, Debug)]
#[command(
    name = "tidy-rs",
    version,
    about = "Fast and minimal CLI file organizer written in Rust",
    long_about = None
)]
struct Cli {
    /// Target directory to organize (defaults to current directory)
    #[arg(default_value = ".")]
    directory: PathBuf,

    /// Preview changes without moving any files
    #[arg(short, long)]
    dry_run: bool,

    /// Also organize source code and config files into a Code directory
    #[arg(short, long)]
    include_code: bool,
}

fn main() {
    let cli = Cli::parse();

    if !cli.directory.exists() || !cli.directory.is_dir() {
        eprintln!("Error: {:?} is not a valid directory.", cli.directory);
        process::exit(1);
    }

    if cli.dry_run {
        println!("Running in dry-run mode on {:?}...", cli.directory);
    }

    match organizer::organize_directory(&cli.directory, cli.dry_run, cli.include_code) {
        Ok(stats) => {
            println!(
                "Done! Processed: {}, Skipped: {}, Errors: {}",
                stats.moved, stats.skipped, stats.errors
            );
            if stats.errors > 0 {
                process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Fatal error: {}", e);
            process::exit(1);
        }
    }
}
