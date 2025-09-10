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
use std::path::PathBuf;
use std::time::Instant;
use tiktoken_rs::p50k_base;

pub fn run(args: Args) -> Result<()> {
    match args.command {
        Commands::Global(global_args) => run_global(global_args),
        Commands::Folder(folder_args) => run_folder(folder_args),
    }
}

fn run_global(args: GlobalArgs) -> Result<()> {
    let start_time = Instant::now();

    let files_to_process = find_files(&args.directories, &args.patterns, &args.exclude)?;

    let bar = if !args.silent {
        let bar = ProgressBar::new(files_to_process.len() as u64);
        bar.set_style(
            ProgressStyle::default_bar()
                .template(
                    "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%) {msg}"
                )
                .unwrap()
                .progress_chars("#>-"),
        );
        Some(bar)
    } else {
        None
    };

    let mut combined_content = String::new();
    let mut files_combined = 0;
    let mut total_tokens = 0;

    let bpe = p50k_base().map_err(|_| AppError::Tokenizer)?;

    // Add summary header at the beginning
    if args.headers {
        combined_content.push_str(&format!(
            "# Combined Files Summary\n\nTotal files: {}\nGenerated at: {}\n\n",
            files_to_process.len(),
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        ));
    }

    for path in &files_to_process {
        if let Some(bar) = &bar {
            bar.set_message(format!("Processing {}", path.display()));
        }
        match read_to_string(path) {
            Ok(content) => {
                let file_tokens = bpe.encode_with_special_tokens(&content).len();
                
                if args.headers {
                    combined_content.push_str(&format!(
                        "---\n# File: {}\n## Tokens: {}\n---\n\n",
                        path.display(),
                        file_tokens
                    ));
                }
                
                total_tokens += file_tokens;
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

    // Add summary footer
    if args.headers {
        combined_content.push_str(&format!(
            "\n---\n# Summary\n- Total files processed: {}\n- Total tokens: {}\n- Average tokens per file: {:.1}\n---\n",
            files_combined,
            total_tokens,
            if files_combined > 0 { total_tokens as f64 / files_combined as f64 } else { 0.0 }
        ));
    }

    if let Some(bar) = &bar {
        bar.finish_with_message("Processing complete!");
    }

    write_output_global(&args.output, &combined_content, &args)?;

    if !args.silent {
        println!(
            "Successfully combined {} files into {}.",
            files_combined,
            args.output.display(),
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
            warn!(
                "Could not get output file metadata for {}.",
                args.output.display()
            );
        }
        println!("Total tokens: {}", total_tokens);
    }

    Ok(())
}

fn run_folder(args: FolderArgs) -> Result<()> {
    let start_time = Instant::now();

    let base_dir = &args.directory;

    let files_to_process = find_files(&[base_dir.clone()], &args.patterns, &args.exclude)?;

    let mut files_by_folder: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    for file in files_to_process {
        if let Some(parent) = file.parent() {
            files_by_folder
                .entry(parent.to_path_buf())
                .or_default()
                .push(file);
        }
    }

    let total_folders = files_by_folder.len();
    let bar = if !args.silent {
        let bar = ProgressBar::new(total_folders as u64);
        bar.set_style(
            ProgressStyle::default_bar()
                .template(
                    "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} folders ({percent}%) {msg}"
                )
                .unwrap()
                .progress_chars("#>-"),
        );
        Some(bar)
    } else {
        None
    };

    for (folder, files) in files_by_folder {
        let folder_name = folder
            .file_name()
            .unwrap_or_default()
            .to_str()
            .unwrap_or_default();
            
        if let Some(bar) = &bar {
            bar.set_message(format!("Processing folder: {}", folder_name));
        }
            
        let prefix = args
            .output
            .file_stem()
            .unwrap_or_default()
            .to_str()
            .unwrap_or_default();
        let output_filename = format!("{}_{}.md", prefix, folder_name);
        let output_path = folder.join(&output_filename);
        
        write_output_folder(&files, &output_path, &args)?;
        
        if !args.silent {
            info!(
                "Combined {} files into {}",
                files.len(),
                output_path.display()
            );
        }
        
        if let Some(bar) = &bar {
            bar.inc(1);
        }
    }

    if let Some(bar) = &bar {
        bar.finish_with_message("All folders processed!");
    }

    if !args.silent {
        let duration = start_time.elapsed();
        println!("Processed {} folders in {:.2?}", total_folders, duration);
    }

    Ok(())
}
