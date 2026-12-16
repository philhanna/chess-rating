/// The canonical rating categories shared by all providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Standard,
    Rapid,
    Blitz,
    Bullet,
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
