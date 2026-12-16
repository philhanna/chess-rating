//! Output formats.

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};

use crate::domain::{Category, RatingProfile};

/// The profile as JSON indented by four spaces.
pub(super) fn json(profile: &RatingProfile) -> serde_json::Result<String> {
    let mut buffer = Vec::new();
    let formatter = PrettyFormatter::with_indent(b"    ");
    profile.serialize(&mut Serializer::with_formatter(&mut buffer, formatter))?;
    Ok(String::from_utf8(buffer).expect("serde_json writes UTF-8"))
}

/// The profile as `key=value` lines, omitting unrated canonical categories.
pub(super) fn text(profile: &RatingProfile) -> String {
    let mut lines = vec![
        format!("provider={}", profile.provider.id()),
        format!("player_id={}", profile.player.id),
        format!("display_name={}", profile.player.display_name),
    ];

    // Canonical categories first, in display order, then the extras, which are
    // listed even when unrated.
    lines.extend(Category::ALL.into_iter().filter_map(|category| {
        let value = profile.ratings.get(category)?;
        Some(format!("{}={value}", category.name()))
    }));
    lines.extend(
        profile
            .extras
            .iter()
            .map(|(name, &value)| format!("{name}={}", rating(value))),
    );
    if let Some(date) = &profile.metadata.as_of {
        lines.push(format!("as_of={date}"));
    }
    lines.push(format!("source_url={}", profile.metadata.source_url));
    lines.join("\n")
}

/// A single rating as text.
pub(super) fn rating(value: Option<u32>) -> String {
    value.map_or_else(|| "Not rated".to_string(), |value| value.to_string())
}
