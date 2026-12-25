//! Error types for the SEO core.

use thiserror::Error;

/// Convenience alias for fallible SEO operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors produced while normalizing, validating, or rendering SEO metadata.
#[derive(Debug, Error)]
pub enum Error {
    /// A URL could not be parsed or resolved against the configured base URL.
    #[error("invalid URL `{value}`: {reason}")]
    InvalidUrl {
        /// The rejected URL or path.
        value: String,
        /// Why parsing or resolution failed.
        reason: String,
    },

    /// A title template is malformed.
    #[error("invalid title template `{0}`: it must contain `%s` exactly once")]
    InvalidTitleTemplate(String),

    /// A robots directive string could not be parsed.
    #[error("invalid robots directive `{0}`")]
    InvalidDirective(String),

    /// JSON serialization failed.
    #[error("serialization failed: {0}")]
    Serialization(String),

    /// A renderer could not produce output.
    #[error("render failed: {0}")]
    Render(String),

    /// A sitemap could not be validated or rendered.
    #[error("sitemap error: {0}")]
    Sitemap(String),

    /// A value failed validation.
    #[error("validation failed: {0}")]
    Validation(String),

    /// File I/O failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error.to_string())
    }
}
