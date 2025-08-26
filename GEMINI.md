# GEMINI Project Analysis: txt-combiner

## Your Role

You are an expert Rust developer specializing in building robust, user-friendly, and production-ready command-line interface (CLI) applications.

## Project Overview

This project is a command-line tool named "txt-combiner" written in Rust. Its purpose is to recursively discover and combine text files (specifically `.txt` and `.md` files) from multiple directories into a single output file. The tool is designed a dual-mode architecture, allowing it to perform two distinct types of combination operations, selected via subcommands with a focus on performance and reliability, featuring memory-efficient streaming, progress tracking, error handling, and flexible filtering options. The core logic is implemented in `src/main.rs` and it utilizes the `clap` library for command-line argument parsing and the `ignore` library for directory traversal.

### Core Objective

The project solves the common problem of aggregating scattered text files. It provides a single, robust tool that can handle two separate user workflows:
Global Combination: Creating one single, large output file from all relevant files in a directory tree. This is useful for creating code review files or large text corpuses.
Per-Folder Combination: Creating multiple, smaller summary files, one inside each subfolder, with filenames based on a prefix and the folder name (e.g., `summary_chapter1.md`).

### Key Features

- **Modular Architecture:** The project is organized into separate modules (`cli`, `error`, `file_processing`, `output`) with a central `lib.rs` file, making the codebase clean, maintainable, and testable.
- **Enhanced CLI:** The command-line interface is more powerful with new options:
      - `--exclude`: To skip specified directories.
      - `--license`: To prepend a license to the output.
      - `--silent`: For quiet operation, ideal for scripting.
- **Robust Error Handling:** The application uses a custom error type (`AppError`) and avoids using `unwrap()`, making it more resilient to errors.
- **Logging:** The application now uses the `log` crate for logging, providing better diagnostics for debugging.
- **High-Performance Discovery:**
      - The global mode uses the ignore crate for fast, parallel file discovery that respects .gitignore rules.
      - The folder mode uses the walkdir crate for efficient directory traversal.
- **Flexible Filtering:** Users can filter files by extension in both modes. The global mode also supports custom ignore files.
- **Memory-Efficient:** All file combination is done using buffered streaming to handle large files without high memory consumption.
- **User-Friendly Interface:** The CLI is built with clap, providing clear help messages, argument parsing, and validation.
- **Accurate Token Counting:** Accurately count tokens using `tiktoken-rs`.
- **Directory Exclusion:** Ignore specific directories.

### Project Structure

The project is structured as follows:

- **`src/main.rs`:** The entry point of the application. It parses command-line arguments and calls the `run` function in `lib.rs`.
- **`src/lib.rs`:** The core logic of the application. It contains the `run` function and defines the modules.
- **`src/cli.rs`:** Defines the command-line interface using `clap`.
- **`src/error.rs`:** Defines the custom error type for the application.
- **`src/file_processing.rs`:** Contains the logic for finding and reading files.
- **`src/output.rs`:** Contains the logic for writing the output file.

## The Recommended Standard: Semantic Versioning (SemVer)

The version number is expressed in a MAJOR.MINOR.PATCH format (e.g., 1.2.5).
MAJOR (e.g., 1.0.0 -> 2.0.0): Incremented for incompatible API changes. For a CLI, the "API" is the command-line interface itself—the flags, arguments, and output.
MINOR (e.g., 1.1.0 -> 1.2.0): Incremented for new functionality added in a backward-compatible way.
PATCH (e.g., 1.1.0 -> 1.1.1): Incremented for backward-compatible bug fixes.

## Cargo.toml Metadata

MUST have these fields:
name: The name of your crate (txt-combiner).
version: The version number (e.g., 1.0.0). Follow Semantic Versioning(SemVer).
authors: "headsink <headsink@gmail.com>"
description: A short, compelling sentence describing what your crate does.
license: A valid SPDX license identifier. For the MIT license, you should use "MIT". You must also have a LICENSE file in your repository.

## Building and Running

### Build

To build the project, use the following command:

```bash
cargo build --release
```

### Run

To run the project, you can use `cargo run` with the desired arguments.

### Testing

The project includes a test suite that can be run with:

```bash
cargo test
```

## Development Conventions

The project follows standard Rust conventions. The code is formatted with `cargo fmt` and linted with `cargo clippy`. The `readme.md` file provides extensive documentation on the tool's features, usage, and technical implementation. Contributions are welcomed and the `readme.md` outlines the process for submitting pull requests.
