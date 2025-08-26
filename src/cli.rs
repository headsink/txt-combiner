use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Directories to search for files
    #[arg(required = true)]
    pub directories: Vec<PathBuf>,

    /// Output filename
    #[arg(short, long, default_value = "output.txt")]
    pub output: PathBuf,

    /// Add headers with the filename before the content of each file
    #[arg(long)]
    pub headers: bool,

    /// Glob patterns to search for
    #[arg(short, long, default_value = "**/*.{txt,md}")]
    pub patterns: String,

    /// Tokenizer model to use for token counting
    #[arg(short, long, default_value = "p50k_base")]
    pub tokenizer: String,

    /// Directories to exclude
    #[arg(short, long)]
    pub exclude: Vec<String>,

    /// Add a license header to the output file
    #[arg(long)]
    pub license: Option<String>,

    /// Suppress the progress bar and other output
    #[arg(long)]
    pub silent: bool,
}
