//! The common shape into which every provider's response is converted.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{PlayerIdentity, Provider, RatingMetadata, Ratings};

/// The normalized result every rating source returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RatingProfile {
    /// The platform the data came from.
    pub provider: Provider,

    /// Whose ratings these are.
    pub player: PlayerIdentity,

    /// Ratings in the categories common to all providers.
    pub ratings: Ratings,

    /// Provider-specific categories that are not canonical.
    pub extras: BTreeMap<String, Option<u32>>,

    /// Where and when the data came from.
    pub metadata: RatingMetadata,
}
