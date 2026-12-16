use serde::Serialize;

/// Supporting information about a rating profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RatingMetadata {
    pub as_of: Option<String>,
    pub source_url: String,
}
