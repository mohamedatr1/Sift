//! Error types for the Sift core library.
//!
//! Error messages never embed log record content, so a failure cannot leak
//! the sensitive values a parser or the redactor was processing.

use std::path::PathBuf;
use thiserror::Error;

/// Result alias used throughout the library.
pub type Result<T> = std::result::Result<T, SiftError>;

/// All errors surfaced by Sift.
#[derive(Debug, Error)]
pub enum SiftError {
    /// An I/O failure. The path (supplied by the operator, not log content)
    /// is included to make the failure actionable.
    #[error("I/O error{f}: {source}", f = .path.as_ref().map(|p| format!(" for {}", p.display())).unwrap_or_default())]
    Io {
        /// Path involved, when known.
        path: Option<PathBuf>,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// No input files were discovered.
    #[error("no input log files found ({0})")]
    NoInputs(String),
    /// Invalid command-line / API argument.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    /// A redaction policy could not be read or compiled.
    #[error("invalid redaction policy: {0}")]
    InvalidPolicy(String),
    /// Refusing to overwrite an existing output target without `--force`.
    #[error("output already exists (pass --force to replace it): {0}")]
    OutputExists(PathBuf),
    /// Output path overlaps an input path.
    #[error("output path overlaps input path: {0}")]
    PathOverlap(String),
    /// Two inputs would map to the same output file.
    #[error("output name collision between inputs: {0}")]
    OutputCollision(String),
    /// Decompression failure (corrupt gzip stream). Record content is not
    /// included.
    #[error("corrupt compressed input ({file}): {reason}")]
    CorruptInput {
        /// Basename of the offending input.
        file: String,
        /// Reason reported by the decoder.
        reason: String,
    },
    /// User-requested shutdown (Ctrl-C / SIGINT / SIGTERM), delivered
    /// through the cooperative cancellation checks. No partial output
    /// is published on this path; exit code 130.
    #[error("interrupted by user (no output published)")]
    Cancelled,
}

impl SiftError {
    /// Wrap an I/O error with an optional path.
    pub fn io(path: Option<PathBuf>, source: std::io::Error) -> Self {
        SiftError::Io { path, source }
    }

    /// Suggested process exit code category: 2 usage, 3 no inputs, 1 other.
    pub fn exit_code(&self) -> u8 {
        match self {
            SiftError::InvalidArgument(_) | SiftError::InvalidPolicy(_) => 2,
            SiftError::NoInputs(_) => 3,
            SiftError::Cancelled => 130,
            _ => 1,
        }
    }
}

impl From<std::io::Error> for SiftError {
    fn from(source: std::io::Error) -> Self {
        SiftError::Io { path: None, source }
    }
}
