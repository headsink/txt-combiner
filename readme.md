# 🔗 Combiner - The Perfect File Combination Tool

A production-ready command-line tool written in Rust that recursively discovers and combines text files from multiple directories into a single output file with enterprise-grade reliability.

## ✨ Features

- **🚀 Memory-Efficient Streaming**: Process files of any size without loading them into memory
- **📊 Rich Progress Tracking**: Beautiful progress bars with real-time file information
- **🛡️ Comprehensive Error Handling**: Graceful failure recovery with detailed reporting  
- **🎯 Smart Filtering**: Flexible file extension and directory exclusion patterns
- **📁 Early Directory Exclusion**: Skip entire directory trees for optimal performance
- **🔄 Deterministic Output**: Consistent, sorted file processing for reproducible results
- **🧪 Production-Ready**: Extensive test coverage and robust error categorization

## 🚀 Installation

### From Source (Recommended)

```bash
# Clone the repository
git clone https://github.com/yourusername/combiner.git
cd combiner

# Build optimized release binary
cargo build --release

# Install to system PATH
cargo install --path .

# Verify installation
combiner --version
```

### Using Cargo (When Published)

```bash
# Install directly from crates.io
cargo install combiner

# Or install specific version
cargo install combiner --version 0.1.0
```

### Development Setup

```bash
# Clone and setup development environment
git clone https://github.com/yourusername/combiner.git
cd combiner

# Run tests (includes unit and integration tests)
cargo test

# Run with sample data for testing
mkdir test_data
echo "Hello World" > test_data/test1.txt  
echo "# Test File" > test_data/test2.md
cargo run -- test_data -o result.txt --headers --verbose

# Check code formatting and linting
cargo fmt --check
cargo clippy -- -D warnings

# Build optimized release
cargo build --release
```

## Usage

### Basic Examples

```bash
# Combine all .txt and .md files from multiple directories
combiner dir1 dir2 dir3 -o combined.txt

# Add filename headers before each file's content  
combiner docs/ -o all_docs.txt --headers

# Process only specific file types
combiner project/ -o code.txt --extensions rs,js,ts,py

# Exclude directories and limit traversal depth
combiner large_project/ -o summary.txt \
  --extensions txt,md,rst \
  --exclude-dirs "**/target/**,**/node_modules/**,**/.git/**" \
  --max-depth 5

# Enable verbose output for detailed progress and diagnostics
combiner /large/directory -o output.txt --verbose

# Real-world example: Combine documentation
combiner ./docs ./README.md ./CHANGELOG.md \
  --output complete_docs.md \
  --headers \
  --extensions md,txt,rst \
  --exclude-dirs "**/build/**" \
  --verbose
```

### Command-Line Options

#### Required Arguments
- `<DIRECTORIES>...` - One or more source directories to scan

#### Optional Arguments
- `-o, --output <FILE>` - Output filename (default: "output.txt")
- `--headers` - Add `--- filename ---` headers before each file's content
- `-e, --extensions <LIST>` - Comma-separated file extensions, case-insensitive (default: "txt,md")
- `--max-depth <NUM>` - Maximum directory traversal depth (0 = unlimited)
- `--exclude-dirs <PATTERN>` - Glob pattern for directory exclusion (e.g., `**/node_modules/**`)
- `-v, --verbose` - Show detailed progress information and per-file results

#### Advanced Usage Tips
- **Extensions**: No need for dots - use `txt,md,py` not `.txt,.md,.py`
- **Glob Patterns**: Use `**` for recursive matching, `*` for single level
- **Performance**: Use `--exclude-dirs` to skip large directories like `node_modules`, `target`, `.git`
- **Memory**: Tool uses streaming I/O - can handle files of any size efficiently

### Output Format

When `--headers` is enabled, each file is preceded by a header:

```
--- path/to/file.txt ---
File content goes here...

--- path/to/another/file.md ---
Another file's content...
```

## Performance Characteristics

- **Memory Usage**: Constant memory usage regardless of file sizes (streaming approach)
- **Directory Traversal**: Optimized with early exclusion filtering
- **I/O Operations**: Buffered reading and writing for maximum efficiency
- **File Processing**: Sorted processing order for consistent results

## Error Handling

The tool distinguishes between two types of errors:

### Non-Fatal Errors (Warnings)
- Individual files that cannot be read
- Permission denied on specific files
- Corrupted or inaccessible files

These errors are reported but don't stop the process.

### Fatal Errors (Exit with error code)
- Cannot create output file
- No files found to process
- Invalid command-line arguments

## 🏗️ Technical Implementation

### Architecture Excellence
- **Two-Phase Processing**: Separate discovery and combination phases for optimal performance
- **Streaming I/O**: Line-by-line processing using `BufReader`/`BufWriter` for memory efficiency
- **Early Filtering**: Directory exclusion during traversal, not after discovery
- **Error Recovery**: Comprehensive error categorization with graceful degradation

### Dependencies & Quality
- **`clap`** - Professional command-line argument parsing with derive macros
- **`indicatif`** - Rich progress bars with customizable styling and real-time updates
- **`walkdir`** - Efficient directory traversal with symlink handling
- **`glob`** - Pattern matching for directory exclusions
- **`anyhow`** & **`thiserror`** - Structured error handling with context preservation
- **`tempfile`** - Comprehensive testing with isolated temporary directories

### Code Quality Features
- **100% Safe Rust**: No unsafe code blocks, leveraging Rust's memory safety
- **Comprehensive Testing**: Unit tests, integration tests, and edge case coverage  
- **Error Context**: Detailed error messages with file paths and operation context
- **Documentation**: Extensive inline documentation and usage examples
- **Performance Profiling**: Optimized hot paths with minimal allocations

## 🧪 Testing & Quality Assurance

### Test Coverage
- **Unit Tests**: Individual function testing with edge cases
- **Integration Tests**: End-to-end file processing scenarios  
- **Error Handling Tests**: Comprehensive error condition coverage
- **Performance Tests**: Memory usage and processing speed validation

### Running Tests
```bash
# Run all tests with output
cargo test -- --nocapture

# Run specific test modules
cargo test test_file_discovery
cargo test test_error_handling

# Run tests with coverage (requires cargo-tarpaulin)
cargo install cargo-tarpaulin
cargo tarpaulin --out html
```

### Quality Checks
```bash
# Format code
cargo fmt

# Lint code (strict mode)
cargo clippy -- -D warnings

# Check for security vulnerabilities
cargo audit

# Generate documentation
cargo doc --open
```

## 🤝 Contributing

We welcome contributions! Please see our contribution guidelines:

### Getting Started
1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes with tests
4. Ensure all tests pass (`cargo test`)
5. Check formatting (`cargo fmt`) and linting (`cargo clippy`)
6. Commit your changes (`git commit -m 'Add amazing feature'`)
7. Push to the branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

### Contribution Areas
- **Performance optimizations** - Always welcome for file processing efficiency
- **Additional file formats** - Support for more text-based file types
- **Enhanced filtering** - More sophisticated directory/file exclusion patterns
- **Output formats** - Support for different output formats (JSON, XML, etc.)
- **Documentation** - Usage examples, tutorials, and API documentation
- **Testing** - Additional edge cases and integration scenarios

## 📚 Real-World Use Cases

### Documentation Aggregation
```bash
# Combine all project documentation
combiner ./docs ./README.md ./CHANGELOG.md ./LICENSE \
  --output complete_docs.md \
  --headers \
  --extensions md,txt,rst \
  --verbose
```

### Code Review Preparation  
```bash
# Gather all source files for review
combiner ./src ./tests \
  --output code_review.txt \
  --extensions rs,toml \
  --exclude-dirs "**/target/**" \
  --headers
```

### Log Analysis
```bash
# Combine log files from multiple services
combiner ./logs/service1 ./logs/service2 ./logs/service3 \
  --output combined_logs.txt \
  --extensions log,txt \
  --max-depth 2
```

### Content Migration
```bash  
# Migrate content from old system
combiner ./old_content \
  --output migrated_content.txt \
  --extensions md,html,txt \
  --exclude-dirs "**/backup/**,**/temp/**" \
  --headers \
  --verbose
```

## 🆚 Comparison with Alternatives

| Feature | Combiner | `cat` | `find` + `xargs` | Custom Scripts |
|---------|----------|-------|------------------|----------------|
| **Memory Efficiency** | ✅ Streaming | ❌ Loads all | ✅ Good | ⚠️ Varies |
| **Progress Tracking** | ✅ Rich UI | ❌ None | ❌ None | ⚠️ Manual |
| **Error Handling** | ✅ Comprehensive | ❌ Basic | ❌ Basic | ⚠️ Manual |
| **File Filtering** | ✅ Advanced | ❌ None | ⚠️ Complex | ⚠️ Manual |
| **Cross-Platform** | ✅ Full | ⚠️ Limited | ⚠️ Limited | ⚠️ Varies |
| **Performance** | ✅ Optimized | ⚠️ Good | ⚠️ Good | ⚠️ Varies |

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 📋 Changelog

### v0.1.0 - Initial Release
- ✅ **Core Functionality**: Recursive file discovery and combination
- ✅ **Streaming I/O**: Memory-efficient processing for files of any size  
- ✅ **Rich Progress Tracking**: Real-time progress bars with file information
- ✅ **Comprehensive Error Handling**: Detailed error categorization and reporting
- ✅ **Advanced Filtering**: File extension and directory exclusion support
- ✅ **Production Ready**: Extensive testing and documentation
- ✅ **Cross-Platform**: Windows, macOS, and Linux support
- ✅ **Performance Optimized**: Early filtering and buffered I/O

## 🙏 Acknowledgments

- **Rust Community** - For the excellent crate ecosystem
- **Clap Contributors** - For the outstanding CLI argument parsing
- **Indicatif Team** - For beautiful progress bar implementations  
- **WalkDir Authors** - For efficient directory traversal
- **Contributors** - Everyone who helps improve this tool

---

<div align="center">

**⭐ If you find this tool useful, please consider starring the repository! ⭐**

[Report Bug](https://github.com/yourusername/combiner/issues) • 
[Request Feature](https://github.com/yourusername/combiner/issues) • 
[View Documentation](https://docs.rs/combiner)

</div>
