use serde::Serialize;

use super::Category;

/// A player's rating in each canonical category; `None` means unrated.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Ratings {
    pub standard: Option<u32>,
    pub rapid: Option<u32>,
    pub blitz: Option<u32>,
    pub bullet: Option<u32>,
    pub correspondence: Option<u32>,
}

impl Ratings {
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
