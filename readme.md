# 🔗 Txt-Combiner - The Perfect File Combination Tool

A production-ready command-line tool written in Rust that recursively discovers and combines text files from multiple directories into a single output file with enterprise-grade reliability.

## ✨ Features

- **🚀 Recursive file combination**: Combine files from multiple directories into a single output file.
- **🎯 Flexible Filtering**: Filter files using glob patterns (e.g., `*.{txt,md}`, `src/**/*.rs`).
- **⚡ Blazing Fast**: Utilizes parallel processing to combine files at high speed.
- **📁 Directory Exclusion**: Ignore specific directories.
- **🤖 Accurate Token Counting**: Accurately count tokens using `tiktoken-rs`.

## Usage

### Basic Examples

```bash
# Combine all .txt and .md files from a directory
txt-combiner . -o combined.txt

# Combine all .rs files in the src directory
txt-combiner . -o rust_files.txt --patterns "src/**/*.rs"

# Combine files from specific directories with headers
txt-combiner dir1 dir2 -o combined_with_headers.txt --headers

# Combine files and count tokens using a specific tokenizer
txt-combiner . -o combined.txt --tokenizer r50k_base
```

### Command-Line Options

#### Required Arguments
- `<DIRECTORIES>...` - One or more source directories to scan

#### Optional Arguments
- `-o, --output <FILE>` - Output filename (default: "output.txt")
- `-p, --patterns <PATTERNS>` - Glob patterns to search for (default: "**/*.{txt,md}")
- `-t, --tokenizer <TOKENIZER>` - Tokenizer model to use for token counting (default: "p50k_base")
- `--headers` - Add `--- filename ---` headers before each file's content
