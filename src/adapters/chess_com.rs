//! Chess.com adapter.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::parsing::{encode, json_rating, parse_json, snake_case};
use crate::application::{FetchError, HttpClient, RatingSource};
use crate::domain::{PlayerIdentity, Provider, RatingMetadata, RatingProfile, Ratings};

/// The provider this module reports in results and errors.
const PROVIDER: Provider = Provider::ChessCom;

/// Ratings from the Chess.com public stats API.
pub struct ChessCom<'a> {
    http: &'a dyn HttpClient,
}

impl<'a> ChessCom<'a> {
    /// Creates a source that makes its requests through `http`.
    pub fn new(http: &'a dyn HttpClient) -> Self {
        Self { http }
    }
}

impl RatingSource for ChessCom<'_> {
    fn fetch(&self, player: &str) -> Result<Option<RatingProfile>, FetchError> {
        let url = format!("https://api.chess.com/pub/player/{}/stats", encode(player));
        let stats: Map<String, Value> = parse_json(PROVIDER, &self.http.get(&url)?)?;

        // The response is an object with one section per kind of activity.
        let mut ratings = Ratings::default();
        let mut extras = BTreeMap::new();
        for (key, section) in &stats {
            // Only chess_* sections with a latest result carry a rating.
            let (Some(category), Some(last)) = (key.strip_prefix("chess_"), section.get("last"))
            else {
                continue;
            };

            // Unrecognized chess_* categories, such as chess960, are kept as extras.
            let rating = json_rating(PROVIDER, &last["rating"])?;
            match category {
                "rapid" => ratings.rapid = rating,
                "blitz" => ratings.blitz = rating,
                "bullet" => ratings.bullet = rating,
                "daily" => ratings.correspondence = rating,
                other => {
                    extras.insert(snake_case(other), rating);
                }
            }
        }

        // The stats endpoint has no player details, so echo what was asked for.
        Ok(Some(RatingProfile {
            provider: PROVIDER,
            player: PlayerIdentity {
                id: player.into(),
                display_name: player.into(),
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
        ChessCom::new(&FakeHttpClient::new(&[Some(body)])).fetch("someplayer")
    }

    #[test]
    fn maps_chess_sections_to_ratings() {
        let body = r#"{
            "chess_blitz": {"last": {"rating": 2500}},
            "chess_bullet": {"last": {"rating": 2600}},
            "chess_rapid": {"last": {"rating": 2400}},
            "chess_daily": {"last": {"rating": 1018}},
            "tactics": {"last": {"rating": 2000}}
        }"#;

        let profile = fetch(body).unwrap().unwrap();

        assert_eq!(
            profile.ratings,
            Ratings {
                standard: None,
                rapid: Some(2400),
                blitz: Some(2500),
                bullet: Some(2600),
                correspondence: Some(1018),
            }
        );
        assert!(profile.extras.is_empty());
        assert_eq!(
            profile.metadata.source_url,
            "https://api.chess.com/pub/player/someplayer/stats"
        );
    }

    #[test]
    fn ignores_sections_without_a_latest_result() {
        let body = r#"{"chess_blitz": {}, "fide": 0, "other": {"last": {"rating": 2000}}}"#;

        let profile = fetch(body).unwrap().unwrap();

        assert_eq!(profile.ratings, Ratings::default());
        assert!(profile.extras.is_empty());
    }

    #[test]
    fn rejects_a_malformed_response() {
        assert!(matches!(
            fetch("{invalid_json: true,}"),
            Err(FetchError::InvalidResponse { .. })
        ));
    }

    #[test]
    fn propagates_http_failures() {
        let http = FakeHttpClient::new(&[None]);

        let result = ChessCom::new(&http).fetch("someplayer");

        assert!(matches!(result, Err(FetchError::Http(_))));
    }
}
