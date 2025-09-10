use crate::cli::{FolderArgs, GlobalArgs};
use crate::error::{AppError, Result};
use std::fs::{read_to_string, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use tiktoken_rs::p50k_base;

pub fn write_output_global(path: &Path, content: &str, args: &GlobalArgs) -> Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    if let Some(license) = &args.license {
        writeln!(writer, "{}", license)?;
        writeln!(writer)?; // Add blank line after license
    }

    writer.write_all(content.as_bytes())?;

    Ok(())
}

pub fn write_output_folder(files: &[PathBuf], output_path: &Path, args: &FolderArgs) -> Result<()> {
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);

    if let Some(license) = &args.license {
        writeln!(writer, "{}", license)?;
        writeln!(writer)?; // Add blank line after license
    }

    let bpe = p50k_base().map_err(|_| AppError::Tokenizer)?;
    let mut total_tokens = 0;
    let mut files_processed = 0;

    // Add summary header for folder
    if args.headers {
        let folder_name = output_path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
            
        writeln!(writer, "# Combined Files from Folder: {}", folder_name)?;
        writeln!(writer, "Total files: {}", files.len())?;
        writeln!(writer, "Generated at: {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"))?;
        writeln!(writer)?;
    }

    for path in files {
        match read_to_string(path) {
            Ok(content) => {
                let file_tokens = bpe.encode_with_special_tokens(&content).len();
                
                if args.headers {
                    writeln!(writer, "---")?;
                    writeln!(writer, "# File: {}", path.display())?;
                    writeln!(writer, "## Tokens: {}", file_tokens)?;
                    writeln!(writer, "---")?;
                    writeln!(writer)?;
                }
                
                total_tokens += file_tokens;
                writer.write_all(content.as_bytes())?;
                if !content.ends_with('\n') {
                    writer.write_all(b"\n")?;
                }
                files_processed += 1;
            }
            Err(e) => {
                log::warn!("Could not read file {}: {}", path.display(), e);
            }
        }
    }

    // Add summary footer for folder
    if args.headers {
        writeln!(writer)?;
        writeln!(writer, "---")?;
        writeln!(writer, "# Summary")?;
        writeln!(writer, "- Files successfully processed: {}", files_processed)?;
        writeln!(writer, "- Total tokens: {}", total_tokens)?;
        if files_processed > 0 {
            writeln!(writer, "- Average tokens per file: {:.1}", total_tokens as f64 / files_processed as f64)?;
        }
        writeln!(writer, "---")?;
    }

    if !args.silent {
        log::info!(
            "Total tokens for {}: {}",
            output_path.display(),
            total_tokens
        );
    }

    Ok(())
}
