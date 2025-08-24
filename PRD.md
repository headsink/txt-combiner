# Product Requirements Document: txt-combiner

**Author:** Gemini

**Date:** 2025-08-24

**Version:** 1.0

## 1. Overview

txt-combiner is a command-line interface (CLI) tool designed for developers and content creators to efficiently combine multiple text files from various directories into a single, consolidated file. It provides flexible filtering options using glob patterns, parallel processing for speed, and token counting for analysis, especially useful for preparing context for Large Language Models (LLMs).

## 2. Goals and Objectives

*   **Primary Goal:** To provide a fast, reliable, and easy-to-use tool for combining text-based files.
*   **Secondary Goal:** To offer valuable metadata, such as token counts, to aid in content analysis and preparation for LLMs.
*   **Target Audience:** Software developers, data scientists, content creators, and anyone working with large collections of text files.

## 3. Features

### 3.1. Core Functionality

*   **File Combination:** Recursively search one or more directories and combine the content of discovered files into a single output file.
*   **Glob-based Filtering:** Allow users to specify which files to include using glob patterns (e.g., `*.rs`, `docs/**/*.md`).
*   **Parallel Processing:** Utilize multi-threading to process files in parallel, significantly improving performance for large numbers of files.

### 3.2. Output and Formatting

*   **Custom Output File:** Users can specify the name and path of the output file.
*   **File Headers:** Optionally, add a header to the beginning of each file's content in the combined output, indicating the original file path.

### 3.3. Token Counting

*   **Accurate Tokenization:** Use the `tiktoken-rs` library to provide an accurate count of the total tokens in the combined text.
*   **Configurable Tokenizer:** Allow users to select the tokenizer model to be used for counting.

### 3.4. User Experience

*   **Progress Bar:** Display a progress bar to show the status of the file combination process.
*   **Performance Statistics:** After completion, display statistics including:
    *   Total time taken.
    *   The size of the output file.
    *   The total number of tokens.

## 4. Command-Line Interface (CLI) Specification

```
USAGE:
    txt-combiner [OPTIONS] <DIRECTORIES>...

ARGS:
    <DIRECTORIES>...    Directories to search for files

OPTIONS:
    -h, --help                     Print help information
    -H, --headers                  Add headers with the filename before the content of each file
    -o, --output <OUTPUT>          Output filename [default: output.txt]
    -p, --patterns <PATTERNS>      Glob patterns to search for [default: **/*.{txt,md}]
    -t, --tokenizer <TOKENIZER>    Tokenizer model to use for token counting [default: p50k_base]
    -V, --version                  Print version information
```

## 5. Technical Requirements

*   **Language:** Rust
*   **Dependencies:**
    *   `clap` (for CLI argument parsing)
    *   `glob` (for glob pattern matching)
    *   `indicatif` (for progress bars)
    *   `rayon` (for parallel processing)
    *   `tiktoken-rs` (for token counting)

## 6. Future Enhancements (Out of Scope for v1.0)

*   **Configuration File:** Allow users to define default settings in a configuration file (e.g., `.combiner.toml`).
*   **Additional Output Formats:** Support for other output formats like JSON or XML, including metadata for each file.
*   **Content Transformation:** Add options to perform simple transformations on the file content, such as find-and-replace.
*   **Dry Run Mode:** A mode to show which files would be combined without actually performing the operation.

## 7. Sample Output

Here is a sample of what the output looks like when combining two files (`sample1.md` and `sample2.md`) with headers enabled:

```shell
target\release\txt-combiner.exe . -o sample_output.md --patterns "**/*.md" --headers
 Successfully combined 5 files into sample_output.md
 Total time taken: 166.69ms
 Output file size: 0.00KB
 Total tokens: 1845
```
