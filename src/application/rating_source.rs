//! The port every rating provider implements.

use thiserror::Error;

use super::HttpError;
use crate::domain::{Candidate, Provider, RatingProfile};

/// A provider of normalized rating data.
pub trait RatingSource {
    /// Looks up `player`, returning `None` if there is no usable rating data.
    fn fetch(&self, player: &str) -> Result<Option<RatingProfile>, FetchError>;
}

/// Why a lookup failed, as opposed to simply finding nothing.
#[derive(Debug, Error)]
pub enum FetchError {
    /// The request itself failed.
    #[error(transparent)]
    Http(#[from] HttpError),

    /// The provider answered with data that could not be understood.
    #[error("unexpected response from {}: {reason}", provider.id())]
    InvalidResponse { provider: Provider, reason: String },

    /// A name search matched several members, so the user has to pick one.
    #[error("multiple members match \"{query}\"")]
    Ambiguous {
        query: String,
        candidates: Vec<Candidate>,
    },
}
