use thiserror::Error;

use super::HttpError;
use crate::domain::{Candidate, Provider, RatingProfile};

/// A provider of normalized rating data.
pub trait RatingSource {
    /// Looks up `player`, returning `None` if there is no usable rating data.
    fn fetch(&self, player: &str) -> Result<Option<RatingProfile>, FetchError>;
}

#[derive(Debug, Error)]
pub enum FetchError {
    #[error(transparent)]
    Http(#[from] HttpError),

    #[error("unexpected response from {}: {reason}", provider.id())]
    InvalidResponse { provider: Provider, reason: String },

    #[error("multiple members match \"{query}\"")]
    Ambiguous {
        query: String,
        candidates: Vec<Candidate>,
    },
}
