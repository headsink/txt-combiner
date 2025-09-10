use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about,
    long_about = r#"
## Usage

### `global` Subcommand

Combines all files from multiple directories into a single output file.

```bash
# Combine all .txt and .md files from a directory
txt-combiner global . -o combined.txt

# Combine all .rs files in the src directory
txt-combiner global . -o rust_files.txt --patterns "src/**/*.rs"

# Combine files from specific directories with headers
txt-combiner global dir1 dir2 -o combined_with_headers.txt --headers

# Combine files and count tokens using a specific tokenizer
txt-combiner global . -o combined.txt --tokenizer r50k_base
```

### `folder` Subcommand

Combines all files in each sub-directory into a separate output file in that same sub-directory.

```bash
# Combine all .txt and .md files in each sub-directory into a summary.txt file
txt-combiner folder . -o summary.txt

# Combine all .rs files in each sub-directory into a rust_files.txt file
txt-combiner folder . -o rust_files.txt --patterns "src/**/*.rs"
```
"#
)]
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
