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
    }

    writer.write_all(content.as_bytes())?;

    Ok(())
}

pub fn write_output_folder(
    files: &[PathBuf],
    output_path: &Path,
    args: &FolderArgs,
) -> Result<()> {
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);

    if let Some(license) = &args.license {
        writeln!(writer, "{}", license)?;
    }

    let bpe = p50k_base().map_err(|_| AppError::Tokenizer)?;
    let mut total_tokens = 0;

    for path in files {
        match read_to_string(&path) {
            Ok(content) => {
                if args.headers {
                    writeln!(writer, "--- a/{}" , path.display())?;
                }
                total_tokens += bpe.encode_with_special_tokens(&content).len();
                writer.write_all(content.as_bytes())?;
                if !content.ends_with('\n') {
                    writer.write_all(b"\n")?;
                }
            }
            Err(e) => {
                log::warn!("Could not read file {}: {}", path.display(), e);
            }
        }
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
