use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Combine files into a single output file
    Global(GlobalArgs),
    /// Combine files in each folder into a separate output file
    Folder(FolderArgs),
}

#[derive(Parser, Debug)]
pub struct GlobalArgs {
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

#[derive(Parser, Debug)]
pub struct FolderArgs {
    /// Directory to search for folders
    #[arg(required = true)]
    pub directory: PathBuf,

    /// Prefix for the output filename, e.g., output_foldername.md
    #[arg(short, long, default_value = "output.md")]
    pub prefix: String,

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
