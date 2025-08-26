use crate::cli::GlobalArgs;
use crate::error::Result;
use ignore::overrides::OverrideBuilder;
use ignore::WalkBuilder;
use std::path::PathBuf;

pub fn find_files(args: &GlobalArgs) -> Result<Vec<PathBuf>> {
    let mut files_to_process = Vec::new();
    for dir in &args.directories {
        let mut override_builder = OverrideBuilder::new(dir);
        override_builder.add(&args.patterns).unwrap();
        for exclusion in &args.exclude {
            override_builder.add(&format!("!{}", exclusion)).unwrap();
        }
        let overrides = override_builder.build().unwrap();
        for result in WalkBuilder::new(dir).overrides(overrides).build() {
            if let Ok(entry) = result {
                if entry.file_type().map_or(false, |ft| ft.is_file()) {
                    files_to_process.push(entry.path().to_path_buf());
                }
            }
        }
    }
    Ok(files_to_process)
}
