use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Glob pattern error: {0}")]
    Glob(#[from] glob::PatternError),
    #[error("Glob error: {0}")]
    GlobError(#[from] glob::GlobError),
    #[error("Ignore error: {0}")]
    Ignore(#[from] ignore::Error),
    #[error("Failed to get tokenizer")]
    Tokenizer,
}

pub type Result<T> = std::result::Result<T, AppError>;
