use std::fs::{File, read_to_string};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use walkdir::WalkDir;

/// A CLI program to recursively search for .txt and .md files and combine them.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Directories to search for files
    #[arg(required = true)]
    directories: Vec<PathBuf>,

    /// Output filename
    #[arg(short, long, default_value = "output.txt")]
    output: PathBuf,

    /// Add headers with the filename before the content of each file
    #[arg(long)]
    headers: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Application error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let args = Args::parse();

    let mut files_to_process = Vec::new();
    for directory in &args.directories {
        if !directory.is_dir() {
            eprintln!("Warning: '{}' is not a valid directory. Skipping.", directory.display());
            continue;
        }

        let walker = WalkDir::new(directory).into_iter();
        for entry in walker.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_file() {
                if let Some(extension) = path.extension().and_then(|s| s.to_str()) {
                    if extension == "txt" || extension == "md" {
                        files_to_process.push(path.to_path_buf());
                    }
                }
            }
        }
    }

    let bar = ProgressBar::new(files_to_process.len() as u64);
    bar.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%) {msg}")
        .unwrap()
        .progress_chars("#>-"));

    let output_file = File::create(&args.output)?;
    let mut writer = BufWriter::new(output_file);
    let mut files_combined = 0;

    for path in files_to_process {
        bar.set_message(format!("Processing {}", path.display()));
        if args.headers {
            writeln!(writer, "--- a/{} ---", path.display())?;
        }

        let content = read_to_string(&path)?;
        writer.write_all(content.as_bytes())?;
        if !content.ends_with('\n') {
            writer.write_all(b"\n")?;
        }
        files_combined += 1;
        bar.inc(1);
    }

    bar.finish_with_message("Done");

    println!("Successfully combined {} files into {}.", files_combined, args.output.display());

    Ok(())
}
