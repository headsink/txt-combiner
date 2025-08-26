pub mod cli;
pub mod error;
pub mod file_processing;
pub mod output;

use crate::cli::{Args, Commands, FolderArgs, GlobalArgs};
use crate::error::{AppError, Result};
use crate::file_processing::find_files;
use crate::output::{write_output_folder, write_output_global};
use indicatif::{ProgressBar, ProgressStyle};
use log::{info, warn};
use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use std::time::Instant;
use tiktoken_rs::p50k_base;
use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;

pub fn run(args: Args) -> Result<()> {
    match args.command {
        Commands::Global(global_args) => run_global(global_args),
        Commands::Folder(folder_args) => run_folder(folder_args),
    }
}

fn run_global(args: GlobalArgs) -> Result<()> {
    let start_time = Instant::now();
    env_logger::init();

    let files_to_process = find_files(&args)?;

    let bar = if !args.silent {
        let bar = ProgressBar::new(files_to_process.len() as u64);
        bar.set_style(
            ProgressStyle::default_bar()
                .template(
                    "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%) {msg}"
                )
                .unwrap()
                .progress_chars("#+-"),
        );
        Some(bar)
    } else {
        None
    };

    let mut combined_content = String::new();
    let mut files_combined = 0;
    let mut total_tokens = 0;

    let bpe = p50k_base().map_err(|_| AppError::Tokenizer)?;

    for path in files_to_process {
        if let Some(bar) = &bar {
            bar.set_message(format!("Processing {}", path.display()));
        }
        match read_to_string(&path) {
            Ok(content) => {
                if args.headers {
                    combined_content.push_str(&format!("---\na/{} ---\n", path.display()));
                }
                total_tokens += bpe.encode_with_special_tokens(&content).len();
                combined_content.push_str(&content);
                if !content.ends_with('\n') {
                    combined_content.push('\n');
                }
                files_combined += 1;
            }
            Err(e) => {
                warn!("Could not read file {}: {}", path.display(), e);
            }
        }
        if let Some(bar) = &bar {
            bar.inc(1);
        }
    }

    if let Some(bar) = &bar {
        bar.finish_with_message("Done\n");
    }

    write_output_global(&args.output, &combined_content, &args)?;

    if !args.silent {
        println!(
            "Successfully combined {} files into {}.",
            files_combined,
            args.output.display()
        );
        let duration = start_time.elapsed();
        println!("Total time taken: {:.2?}", duration);

        if let Ok(metadata) = std::fs::metadata(&args.output) {
            let file_size = metadata.len();
            let file_size_kb = file_size as f64 / 1024.0;
            let file_size_mb = file_size_kb / 1024.0;

            if file_size_mb >= 1.0 {
                println!("Output file size: {:.2} MB", file_size_mb);
            } else {
                println!("Output file size: {:.2} KB", file_size_kb);
            }
        } else {
            eprintln!("Warning: Could not get output file. I will try to continue.");
        }
        println!("Total tokens: {}", total_tokens);
    }

    Ok(())
}

"""fn run_folder(args: FolderArgs) -> Result<()> {
    let start_time = Instant::now();
    env_logger::init();

    let base_dir = &args.directory;

    let files_to_process = find_files_in_folder(base_dir, &args)?;

    let mut files_by_folder: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    for file in files_to_process {
        if let Some(parent) = file.parent() {
            files_by_folder
                .entry(parent.to_path_buf())
                .or_default()
                .push(file);
        }
    }

    for (folder, files) in files_by_folder {
        let folder_name = folder
            .file_name()
            .unwrap_or_default()
            .to_str()
            .unwrap_or_default();
        let output_filename = format!("{}_{}.md", args.prefix.trim_end_matches(".md"), folder_name);
        let output_path = folder.join(&output_filename);
        write_output_folder(&files, &output_path, &args)?;
        if !args.silent {
            info!("Combined {} files into {}", files.len(), output_path.display());
        }
    }

    if !args.silent {
        let duration = start_time.elapsed();
        println!("Total time taken: {:.2?}", duration);
    }

    Ok(())
}""

fn find_files_in_folder(dir: &Path, args: &FolderArgs) -> Result<Vec<PathBuf>> {
    let mut files_to_process = Vec::new();
    let mut override_builder = OverrideBuilder::new(dir);
    override_builder.add(&args.patterns)?;
    let overrides = override_builder.build()?;
    for result in WalkBuilder::new(dir).overrides(overrides).build() {
        if let Ok(entry) = result {
            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                files_to_process.push(entry.path().to_path_buf());
            }
        }
    }
    Ok(files_to_process)
}
