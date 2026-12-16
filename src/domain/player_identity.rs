//! The player a profile describes.

use serde::Serialize;

/// Who a rating profile belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerIdentity {
    /// The provider's identifier. Where the provider returns none, this is
    /// the text the player was looked up by.
    pub id: String,

    /// A human-readable name, falling back to the identifier.
    pub display_name: String,
}
