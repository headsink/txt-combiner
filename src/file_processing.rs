use crate::cli::Args;
use crate::error::Result;
use glob::glob;
use log::warn;
use rayon::prelude::*;
use std::path::PathBuf;

pub fn find_files(args: &Args) -> Result<Vec<PathBuf>> {
    let files_to_process: Vec<PathBuf> = args
        .directories
        .par_iter()
        .flat_map(|dir| {
            let pattern = dir.join(&args.patterns);
            match glob(pattern.to_str().unwrap()) {
                Ok(paths) => paths
                    .filter_map(|p| match p {
                        Ok(path) => Some(path),
                        Err(e) => {
                            warn!("Failed to read path: {}", e);
                            None
                        }
                    })
                    .collect(),
                Err(e) => {
                    warn!("Invalid glob pattern: {}", e);
                    vec![]
                }
            }
        })
        .filter(|path| {
            !args.exclude.iter().any(|p| path.to_str().unwrap().contains(p))
        })
        .collect();
    Ok(files_to_process)
}