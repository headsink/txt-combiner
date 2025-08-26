use crate::cli::Args;
use crate::error::Result;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn write_output(path: &Path, content: &str, args: &Args) -> Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    if let Some(license) = &args.license {
        writeln!(writer, "{}", license)?;
    }

    writer.write_all(content.as_bytes())?;

    Ok(())
}
