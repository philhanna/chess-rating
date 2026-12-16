use serde::Serialize;

use super::Category;

/// A supported rating platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Uscf,
    Lichess,
    ChessCom,
    Fide,
}

impl Provider {
    /// The category reported when the user does not choose one.
    pub fn default_category(self) -> Category {
        match self {
            Self::ChessCom => Category::Rapid,
            Self::Uscf | Self::Lichess | Self::Fide => Category::Standard,
        }
    }

    /// The stable identifier used in output.
    pub fn id(self) -> &'static str {
        match self {
            Self::Uscf => "uscf",
            Self::Lichess => "lichess",
            Self::ChessCom => "chesscom",
            Self::Fide => "fide",
        }
    }
}
