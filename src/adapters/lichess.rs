//! Lichess adapter.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::parsing::{encode, json_rating, parse_json, snake_case};
use crate::application::{FetchError, HttpClient, RatingSource};
use crate::domain::{PlayerIdentity, Provider, RatingMetadata, RatingProfile, Ratings};

/// The provider this module reports in results and errors.
const PROVIDER: Provider = Provider::Lichess;

/// Ratings from the Lichess user API.
pub struct Lichess<'a> {
    http: &'a dyn HttpClient,
}

/// The parts of the user response that are used.
#[derive(Deserialize)]
struct User {
    /// The lowercase account identifier.
    id: Option<String>,

    /// The account name with its original capitalization.
    username: Option<String>,

    /// Performance records keyed by category. Their shapes vary, so they are
    /// left as raw JSON.
    perfs: Map<String, Value>,
}

impl<'a> Lichess<'a> {
    /// Creates a source that makes its requests through `http`.
    pub fn new(http: &'a dyn HttpClient) -> Self {
        Self { http }
    }
}

impl RatingSource for Lichess<'_> {
    fn fetch(&self, player: &str) -> Result<Option<RatingProfile>, FetchError> {
        let url = format!("https://lichess.org/api/user/{}", encode(player));
        let user: User = parse_json(PROVIDER, &self.http.get(&url)?)?;

        let mut ratings = Ratings::default();
        let mut extras = BTreeMap::new();
        for (category, perf) in &user.perfs {
            // Skip the placeholders returned for categories never played.
            let played = perf["games"].as_u64().is_some_and(|games| games > 0);
            let Some(value) = perf.get("rating").filter(|_| played) else {
                continue;
            };

            // Entries without a game count or rating were skipped above; the rest are
            // sorted into canonical categories and extras.
            let rating = json_rating(PROVIDER, value)?;
            match category.as_str() {
                "classical" => ratings.standard = rating,
                "rapid" => ratings.rapid = rating,
                "blitz" => ratings.blitz = rating,
                "bullet" => ratings.bullet = rating,
                "correspondence" => ratings.correspondence = rating,
                other => {
                    extras.insert(snake_case(other), rating);
                }
            }
        }

        Ok(Some(RatingProfile {
            provider: PROVIDER,
            player: PlayerIdentity {
                id: user.id.unwrap_or_else(|| player.into()),
                display_name: user.username.unwrap_or_else(|| player.into()),
            },
            ratings,
            extras,
            metadata: RatingMetadata {
                as_of: None,
                source_url: url,
            },
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::fake_http_client::FakeHttpClient;

    /// Looks up a player against a canned response body.
    fn fetch(body: &str) -> Result<Option<RatingProfile>, FetchError> {
        Lichess::new(&FakeHttpClient::new(&[Some(body)])).fetch("fallback")
    }

    #[test]
    fn keeps_only_played_categories() {
        let body = r#"{"id": "tp", "username": "Test Player", "perfs": {
            "bullet": {"games": 5, "rating": 1500},
            "blitz": {"games": 10, "rating": 1600},
            "rapid": {"games": 0, "rating": 1400},
            "classical": {"games": 7, "rating": 1700},
            "correspondence": {"games": 4, "rating": 1550},
            "puzzle": {"games": 3, "rating": 2100},
            "ultraBullet": {"games": 8, "rating": 1800},
            "storm": {"runs": 3, "score": 20}
        }}"#;

        let profile = fetch(body).unwrap().unwrap();

        assert_eq!(profile.player.id, "tp");
        assert_eq!(profile.player.display_name, "Test Player");
        assert_eq!(
            profile.ratings,
            Ratings {
                standard: Some(1700),
                rapid: None,
                blitz: Some(1600),
                bullet: Some(1500),
                correspondence: Some(1550),
            }
        );
        assert_eq!(
            profile.extras,
            BTreeMap::from([
                ("puzzle".into(), Some(2100)),
                ("ultra_bullet".into(), Some(1800))
            ])
        );
    }

    #[test]
    fn requests_the_user_endpoint() {
        let http = FakeHttpClient::new(&[Some(r#"{"perfs": {}}"#)]);

        let profile = Lichess::new(&http).fetch("testplayer").unwrap().unwrap();

        let url = "https://lichess.org/api/user/testplayer";
        assert_eq!(*http.requests.borrow(), [url]);
        assert_eq!(profile.metadata.source_url, url);
        assert_eq!(profile.player.id, "testplayer");
    }

    #[test]
    fn rejects_a_malformed_response() {
        assert!(matches!(
            fetch("{"),
            Err(FetchError::InvalidResponse { .. })
        ));
    }
}
