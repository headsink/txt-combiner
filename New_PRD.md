### **Project Overview: `txt-combiner` CLI Tool**

#### **1. High-Level Summary**

`txt-combiner` is a command-line interface (CLI) application built in Rust. Its primary function is to discover and combine text files from a directory structure. The tool is designed with a dual-mode architecture, allowing it to perform two distinct types of combination operations, selected via subcommands.

#### **2. Core Objective**

The project solves the common problem of aggregating scattered text files. It provides a single, robust tool that can handle two separate user workflows:
1.  **Global Combination:** Creating one single, large output file from all relevant files in a directory tree. This is useful for creating code review files or large text corpuses.
2.  **Per-Folder Combination:** Creating multiple, smaller summary files, one inside each subfolder. This is useful for summarizing content on a per-chapter or per-module basis.

#### **3. Key Features**

*   **Dual-Mode Operation:** Uses `global` and `folder` subcommands to switch between functionalities.
*   **High-Performance Discovery:**
    *   The `global` mode uses the `ignore` crate for fast, parallel file discovery that respects `.gitignore` rules.
    *   The `folder` mode uses the `walkdir` crate for efficient directory traversal.
*   **Flexible Filtering:** Users can filter files by extension in both modes. The `global` mode also supports custom ignore files.
*   **Memory-Efficient:** All file combination is done using buffered streaming to handle large files without high memory consumption.
*   **Modular & Maintainable Codebase:** The logic for each subcommand is separated into its own module, and shared functionality is placed in a `utils` module.
*   **User-Friendly Interface:** The CLI is built with `clap`, providing clear help messages, argument parsing, and validation.

---

#### **4. Architecture & Design**

*   **Technology Stack:**
    *   **Language:** Rust (Stable)
    *   **CLI Parsing:** `clap` (derive feature)
    *   **File Discovery:** `ignore` (for `global` mode), `walkdir` (for `folder` mode)
    *   **User Feedback:** `indicatif`
    *   **Error Handling:** `anyhow`
*   **Architectural Pattern:** The application employs a **subcommand-based modular architecture**. The `main.rs` file acts as a simple dispatcher that routes control to the appropriate module (`global_mode.rs` or `folder_mode.rs`) based on the user's input. This keeps the concerns of each mode completely separate.

---

#### **5. File Structure Breakdown (`src/`)**

```
src/
├── main.rs         # Main entry point. Parses CLI arguments and dispatches to the correct mode handler.
├── cli.rs          # Defines the entire CLI structure: the main app, subcommands ('global', 'folder'), and all their respective arguments using `clap`. This is the API blueprint.
├── global_mode.rs  # Contains all logic for the 'global' subcommand. Responsible for parallel discovery and single-file combination.
├── folder_mode.rs  # Contains all logic for the 'folder' subcommand. Responsible for per-directory discovery and combination.
└── utils.rs        # Contains shared helper functions used by both modes to avoid code duplication (e.g., `append_file_content`).
```

---

#### **6. Command-Line Interface (CLI) Specification**

The CLI is structured with two primary subcommands:

1.  **`txt-combiner global [ARGS]`**
    *   **Purpose:** Combines all matching files into a single output file.
    *   **Arguments:**
        *   `root_path`: The directory to start searching from. (Default: `.`)
        *   `--output` (`-o`): The path for the single combined output file.
        *   `--extensions` (`-e`): Comma-separated list of file extensions to include.
        *   `--headers`: A flag to add file path headers to the output.
        *   `--ignore-file`: Path to a `.gitignore`-style file.

2.  **`txt-combiner folder [ARGS]`**
    *   **Purpose:** Creates a summary file inside each subfolder.
    *   **Arguments:**
        *   `root_path`: The directory to start searching from. (Default: `.`)
        *   `--prefix` (`-p`): The prefix for the generated summary files (e.g., "Combined").
        *   `--extensions` (`-e`): Comma-separated list of file extensions to include.
        *   `--headers`: A flag to add filename headers to the output.
        *   `--dry-run`: A flag to preview actions without creating files.

---

#### **7. Core Logic Flow (Execution Walkthroughs)**

**A. `global` Mode Execution Flow:**

1.  The user runs `txt-combiner global ...`.
2.  `main.rs` parses the command and calls `global_mode::run_global_mode()`.
3.  Inside `global_mode`, the `discover_files_for_global_mode()` function is called.
    *   It configures an `ignore::WalkBuilder` with the specified root path, extensions, and ignore file.
    *   It executes a **parallel walk** of the directory tree, collecting all valid, non-ignored file paths into a single `Vec<PathBuf>`.
4.  The list of files is sorted alphabetically for deterministic output.
5.  `run_global_mode` then creates a single output file.
6.  It iterates through the sorted list of file paths. For each file:
    *   It optionally writes a header.
    *   It calls `utils::append_file_content()` to stream the file's content into the output buffer.
7.  The final buffer is flushed to disk.

**B. `folder` Mode Execution Flow:**

1.  The user runs `txt-combiner folder ...`.
2.  `main.rs` parses the command and calls `folder_mode::run_folder_mode()`.
3.  Inside `folder_mode`, the `find_subdirectories()` function is called.
    *   It uses `walkdir` to find all subdirectories (at `min_depth(1)`).
    *   It returns a `Vec<PathBuf>` containing the paths to these subfolders.
4.  `run_folder_mode` iterates through this list of **directories**.
5.  For each directory, it calls `process_single_directory()`.
    *   This function performs a **non-recursive** scan of the files directly inside the current subfolder.
    *   It filters these files by extension and ensures it doesn't try to combine a previously generated output file.
    *   If matching files are found, it creates the local summary file (e.g., `"Combined <FolderName>.md"`).
    *   It iterates through the (locally sorted) list of files and uses `utils::append_file_content()` to combine them into the new summary file.
6.  The process repeats for the next directory until the list is exhausted.