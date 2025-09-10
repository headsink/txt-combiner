use crate::error::Result;
use ignore::overrides::OverrideBuilder;
use ignore::WalkBuilder;
use std::path::PathBuf;

pub fn find_files(
    directories: &[PathBuf],
    patterns: &str,
    exclude: &[String],
) -> Result<Vec<PathBuf>> {
    let mut files_to_process = Vec::new();
    for dir in directories {
        let mut override_builder = OverrideBuilder::new(dir);
        override_builder.add(patterns)?;
        for exclusion in exclude {
            override_builder.add(&format!("!{}", exclusion))?;
        }
        let overrides = override_builder.build()?;
        for result in WalkBuilder::new(dir).overrides(overrides).build().flatten() {
            if result.file_type().is_some_and(|ft| ft.is_file()) {
                files_to_process.push(result.path().to_path_buf());
            }
        }
    }
    Ok(files_to_process)
}
