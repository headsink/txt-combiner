use crate::cli::Args;
use crate::error::Result;
use glob::glob;
use rayon::prelude::*;
use std::path::PathBuf;

pub fn find_files(args: &Args) -> Result<Vec<PathBuf>> {
    let files_to_process: Vec<PathBuf> = args
        .directories
        .par_iter()
        .flat_map(|dir| {
            let pattern = dir.join(&args.patterns);
            glob(pattern.to_str().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .collect::<Vec<PathBuf>>()
        })
        .filter(|path| {
            !args.exclude.iter().any(|p| path.to_str().unwrap().contains(p))
        })
        .collect();
    Ok(files_to_process)
}
