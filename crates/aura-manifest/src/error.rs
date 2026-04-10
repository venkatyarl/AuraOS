use thiserror::Error;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("Parse error: {0}")]
    ParseError(String),
    #[error("IO error: {0}")]
    IoError(String),
    #[error("Validation error: {0}")]
    ValidationError(String),
    #[error("Invalid bundle ID '{0}': must be reverse-DNS format (e.g. com.company.app)")]
    InvalidBundleId(String),
    #[error("Missing required field: {0}")]
    MissingField(String),
    #[error("Intent '{0}' declares unknown capability: {1}")]
    UnknownCapability(String, String),
}
