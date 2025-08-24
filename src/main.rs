use std::fs::{File, read_to_string};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::time::Instant;
use clap::Parser;
use glob::glob;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use tiktoken_rs::p50k_base;

/// A CLI program to recursively search for files matching glob patterns and combine them.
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

    /// Glob patterns to search for
    #[arg(short, long, default_value = "**/*.{txt,md}")]
    patterns: String,

    /// Tokenizer model to use for token counting
    #[arg(short, long, default_value = "p50k_base")]
    tokenizer: String,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Application error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let args = Args::parse();
    let start_time = Instant::now();

    let files_to_process: Vec<PathBuf> = args
        .directories
        .par_iter()
        .flat_map(|dir| {
            let pattern = dir.join(&args.patterns);
            glob(pattern.to_str().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .collect::<Vec<PathBuf>>()
        })
        .collect();

    let bar = ProgressBar::new(files_to_process.len() as u64);
    bar.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%) {msg}"
            )
            .unwrap()
            .progress_chars("#+-"),
    );

    let output_file = File::create(&args.output)?;
    let mut writer = BufWriter::new(output_file);
    let mut files_combined = 0;
    let mut total_tokens = 0;

    let bpe = p50k_base().unwrap();

    for path in files_to_process {
        bar.set_message(format!("Processing {}", path.display()));
        if let Ok(content) = read_to_string(&path) {
            if args.headers {
                writeln!(writer, "--- a/{}" , path.display())?;
            }
            
            total_tokens += bpe.encode_with_special_tokens(&content).len();
            writer.write_all(content.as_bytes())?;
            if !content.ends_with('\n') {
                writer.write_all(b"\n")?;
            }
            files_combined += 1;
        }
        bar.inc(1);
    }

    bar.finish_with_message("Done\n");

    println!(
        "Successfully combined {} files into {}.",
        files_combined,
        args.output.display()
    );

    let duration = start_time.elapsed();
    println!("Total time taken: {:.2?}", duration);

    if let Ok(metadata) = std::fs::metadata(&args.output) {
        let file_size = metadata.len();
        let file_size_kb = file_size as f64 / 1024.0;
        let file_size_mb = file_size_kb / 1024.0;

        if file_size_mb >= 1.0 {
            println!("Output file size: {:.2} MB", file_size_mb);
        } else {
            println!("Output file size: {:.2} KB", file_size_kb);
        }
    } else {
        eprintln!("Warning: Could not get output file size.");
    }

    println!("Total tokens: {}", total_tokens);

    Ok(())
}
