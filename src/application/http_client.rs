//! The port for outbound web requests.

use thiserror::Error;

/// Outbound HTTP.
pub trait HttpClient {
    /// Returns the body of a successful GET of `url`.
    fn get(&self, url: &str) -> Result<String, HttpError>;
}

/// Why a request produced no body.
#[derive(Debug, Error)]
pub enum HttpError {
    /// The server answered with an error status.
    #[error("HTTP status {status} for url: {url}")]
    Status { status: u16, url: String },

    /// No usable response arrived: DNS, connection, timeout, TLS and the like,
    /// or a body that could not be read.
    #[error("request to {url} failed: {reason}")]
    Transport { url: String, reason: String },
}
