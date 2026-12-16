//! Time-control categories.

/// The canonical rating categories shared by all providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Slow, over-the-board style play; Lichess calls it "classical".
    Standard,

    /// Faster than standard but slower than blitz.
    Rapid,

    /// Fast games of a few minutes per side.
    Blitz,

    /// The fastest games.
    Bullet,

    /// Games played over days; Chess.com calls it "daily".
    Correspondence,
}

impl Category {
    /// Every category, in display order.
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Rapid,
        Self::Blitz,
        Self::Bullet,
        Self::Correspondence,
    ];

    /// The lowercase name used as a key in output.
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Rapid => "rapid",
            Self::Blitz => "blitz",
            Self::Bullet => "bullet",
            Self::Correspondence => "correspondence",
        }
    }
}
