# 🔗 Txt-Combiner - The Perfect File Combination Tool

A production-ready command-line tool written in Rust that recursively discovers and combines text files from multiple directories into a single output file with enterprise-grade reliability.

## ✨ Features

- **🚀 Dual-Mode Operation**: Choose between `global` and `folder` subcommands for flexible file combination.
- **🎯 Flexible Filtering**: Filter files using glob patterns (e.g., `*.{txt,md}`, `src/**/*.rs`).
- **⚡ Blazing Fast**: Utilizes parallel processing to combine files at high speed.
- **📁 Directory Exclusion**: Ignore specific directories.
- **🤖 Accurate Token Counting**: Accurately count tokens using `tiktoken-rs`.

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

## Command-Line Options

### `global` Subcommand

#### Required Arguments
- `<DIRECTORIES>...` - One or more source directories to scan

#### Optional Arguments
- `-o, --output <FILE>` - Output filename (default: "output.txt")
- `-p, --patterns <PATTERNS>` - Glob patterns to search for (default: "**/*.{txt,md}")
- `-t, --tokenizer <TOKENIZER>` - Tokenizer model to use for token counting (default: "p50k_base")
- `--headers` - Add `--- filename ---` headers before each file's content
- `--exclude <EXCLUDE>` - Directories to exclude
- `--license <LICENSE>` - Add a license header to the output file
- `--silent` - Suppress the progress bar and other output

### `folder` Subcommand

#### Required Arguments
- `<DIRECTORY>` - The root directory to scan

#### Optional Arguments
- `-p, --prefix <PREFIX>` - The prefix for the output filename (default: "output"). The final filename will be `<prefix>_<foldername>.md`.
- `-p, --patterns <PATTERNS>` - Glob patterns to search for (default: "**/*.{txt,md}")
- `-t, --tokenizer <TOKENIZER>` - Tokenizer model to use for token counting (default: "p50k_base")
- `--headers` - Add `--- filename ---` headers before each file's content
- `--exclude <EXCLUDE>` - Directories to exclude
- `--license <LICENSE>` - Add a license header to the output file
- `--silent` - Suppress the progress bar and other output