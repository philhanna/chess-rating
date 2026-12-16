//! Provenance of a rating profile.

use serde::Serialize;

/// Supporting information about a rating profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RatingMetadata {
    /// The date the ratings took effect, as the provider formats it. Only
    /// US Chess supplies one.
    pub as_of: Option<String>,

    /// The URL the ratings were read from.
    pub source_url: String,
}
