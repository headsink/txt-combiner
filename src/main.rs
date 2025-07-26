use std::fs::{File, read_to_string};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use clap::Parser;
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
    
    // Create the output file and wrap it in a BufWriter for efficient writing.
    let output_file = File::create(&args.output)?;
    let mut writer = BufWriter::new(output_file);

    let mut files_combined = 0;

    for directory in &args.directories {
        if !directory.is_dir() {
            // Print to stderr and continue, as this is a non-fatal warning.
            eprintln!("Warning: '{}' is not a valid directory. Skipping.", directory.display());
            continue;
        }

        let walker = WalkDir::new(directory).into_iter();

        for entry in walker.filter_map(Result::ok) {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            // Check if the file has a .txt or .md extension.
            if let Some(extension) = path.extension().and_then(|s| s.to_str()) {
                if extension == "txt" || extension == "md" {
                    // If headers are enabled, write the file path header to the buffer.
                    if args.headers {
                        writeln!(writer, "--- a/{} ---", path.display())?;
                    }
                    
                    // Read the file's content.
                    let content = read_to_string(path)?;

                    // Write the content to the buffer.
                    writer.write_all(content.as_bytes())?;
                    println!("Writing the file {}", path.display());
                    
                    // Ensure there's a newline after the file's content for clean separation.
                    if !content.ends_with('\n') {
                        writer.write_all(b"\n")?;
                    }

                    files_combined += 1;
                }
            }
        }
    }

    // The BufWriter will be automatically flushed when `writer` goes out of scope here.
    // An explicit flush() could be called if we needed to ensure writes happened before this point.
    // writer.flush()?;

    println!("Successfully combined {} files into {}.", files_combined, args.output.display());

    Ok(())
}