use thiserror::Error;

/// Outbound HTTP.
pub trait HttpClient {
    /// Returns the body of a successful GET of `url`.
    fn get(&self, url: &str) -> Result<String, HttpError>;
}

/// Why a request produced no body.
#[derive(Debug, Error)]
pub enum HttpError {
    #[error("HTTP status {status} for url: {url}")]
    Status { status: u16, url: String },

    #[error("request to {url} failed: {reason}")]
    Transport { url: String, reason: String },
}
