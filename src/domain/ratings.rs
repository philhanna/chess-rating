//! Ratings by time control.

use serde::Serialize;

use super::Category;

/// A player's rating in each canonical category; `None` means unrated.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Ratings {
    /// The standard (classical) rating.
    pub standard: Option<u32>,

    /// The rapid rating.
    pub rapid: Option<u32>,

    /// The blitz rating.
    pub blitz: Option<u32>,

    /// The bullet rating.
    pub bullet: Option<u32>,

    /// The correspondence (daily) rating.
    pub correspondence: Option<u32>,
}

impl Ratings {
    /// The rating in `category`, or `None` if the player has none.
    pub fn get(&self, category: Category) -> Option<u32> {
        match category {
            Category::Standard => self.standard,
            Category::Rapid => self.rapid,
            Category::Blitz => self.blitz,
            Category::Bullet => self.bullet,
            Category::Correspondence => self.correspondence,
        }
    }
}
