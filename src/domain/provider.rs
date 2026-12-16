//! The platforms ratings can be fetched from.

use serde::Serialize;

use super::Category;

/// A supported rating platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    /// The United States Chess Federation (US Chess).
    Uscf,

    /// lichess.org.
    Lichess,

    /// chess.com.
    ChessCom,

    /// The International Chess Federation.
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
