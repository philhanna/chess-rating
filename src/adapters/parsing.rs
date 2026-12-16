//! Helpers shared by the provider adapters.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::application::FetchError;
use crate::domain::Provider;

/// Everything but the URL "unreserved" characters.
const RESERVED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Deserializes a response body, reporting failure against `provider`.
pub(super) fn parse_json<T: DeserializeOwned>(
    provider: Provider,
    body: &str,
) -> Result<T, FetchError> {
    serde_json::from_str(body).map_err(|error| invalid(provider, error.to_string()))
}

/// Converts a JSON rating, which may be missing, numeric or text.
pub(super) fn json_rating(provider: Provider, value: &Value) -> Result<Option<u32>, FetchError> {
    match value {
        // Indexing a missing key in a `Value` also yields `Null`.
        Value::Null => Ok(None),
        Value::String(text) => text_rating(provider, text),

        // Anything else must be a whole, non-negative number that fits.
        other => other
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| invalid(provider, format!("invalid rating {other}"))),
    }
}

/// Converts a textual rating; blank and "Not rated" mean unrated.
pub(super) fn text_rating(provider: Provider, text: &str) -> Result<Option<u32>, FetchError> {
    let text = text.trim();
    if text.is_empty() || text.eq_ignore_ascii_case("not rated") {
        return Ok(None);
    }
    text.parse()
        .map(Some)
        .map_err(|_| invalid(provider, format!("invalid rating \"{text}\"")))
}

/// Builds the error for a response that cannot be understood.
pub(super) fn invalid(provider: Provider, reason: impl Into<String>) -> FetchError {
    FetchError::InvalidResponse {
        provider,
        reason: reason.into(),
    }
}

/// Converts a provider's category name, such as `ultraBullet`, to snake_case.
pub(super) fn snake_case(name: &str) -> String {
    // `previous` is the last input character, used to spot camelCase humps.
    let mut result = String::new();
    let mut previous: Option<char> = None;
    for c in name.chars() {
        // A run of other characters becomes one underscore, never a leading one.
        if !c.is_ascii_alphanumeric() {
            if !result.is_empty() && !result.ends_with('_') {
                result.push('_');
            }
        } else {
            // An uppercase letter after a lowercase letter or digit starts a word.
            let camel_boundary = c.is_ascii_uppercase()
                && previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
            if camel_boundary {
                result.push('_');
            }
            result.push(c.to_ascii_lowercase());
        }
        previous = Some(c);
    }
    result.trim_end_matches('_').to_string()
}

/// Percent-encodes text for use as a URL path segment or query value.
pub(super) fn encode(text: &str) -> String {
    utf8_percent_encode(text, RESERVED).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_cases_category_names() {
        assert_eq!(snake_case("ultraBullet"), "ultra_bullet");
        assert_eq!(snake_case("Bullet Arena"), "bullet_arena");
        assert_eq!(snake_case("chess960"), "chess960");
        assert_eq!(snake_case("  A -- b  "), "a_b");
    }

    #[test]
    fn normalizes_text_ratings() {
        let rating = |text| text_rating(Provider::Fide, text);
        assert_eq!(rating(" 2835 ").unwrap(), Some(2835));
        assert_eq!(rating("Not Rated").unwrap(), None);
        assert_eq!(rating("").unwrap(), None);
        assert!(rating("n/a").is_err());
    }
}
