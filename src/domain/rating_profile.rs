use std::collections::BTreeMap;

use serde::Serialize;

use super::{PlayerIdentity, Provider, RatingMetadata, Ratings};

/// The normalized result every rating source returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RatingProfile {
    pub provider: Provider,
    pub player: PlayerIdentity,
    pub ratings: Ratings,

    /// Provider-specific categories that are not canonical.
    pub extras: BTreeMap<String, Option<u32>>,
    pub metadata: RatingMetadata,
}
