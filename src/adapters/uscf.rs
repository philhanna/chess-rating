use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::parsing::{encode, json_rating, parse_json};
use crate::application::{FetchError, HttpClient, RatingSource};
use crate::domain::{Candidate, PlayerIdentity, Provider, RatingMetadata, RatingProfile, Ratings};

const PROVIDER: Provider = Provider::Uscf;
const MEMBERS_URL: &str = "https://ratings-api.uschess.org/api/v1/members";

/// Ratings from the US Chess ratings API. The player may be a member ID or a name.
pub struct Uscf<'a> {
    http: &'a dyn HttpClient,
}

#[derive(Deserialize)]
struct Page<T> {
    items: Option<Vec<T>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    id: String,
    #[serde(default)]
    first_name: String,
    #[serde(default)]
    last_name: String,
    state_rep: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Section {
    end_date: Option<String>,
    rating_records: Option<Vec<RatingRecord>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RatingRecord {
    #[serde(default)]
    post_rating: Value,
}

impl<'a> Uscf<'a> {
    pub fn new(http: &'a dyn HttpClient) -> Self {
        Self { http }
    }

    /// Finds the single member matching `name`.
    fn resolve(&self, name: &str) -> Result<Option<Member>, FetchError> {
        // The API expects form encoding, with `+` for spaces.
        let url = format!("{MEMBERS_URL}?Fuzzy={}", form_encode(name));
        let page: Page<Member> = parse_json(PROVIDER, &self.http.get(&url)?)?;
        let mut members = page.items.unwrap_or_default();

        if members.len() > 1 {
            return Err(FetchError::Ambiguous {
                query: name.into(),
                candidates: members.into_iter().map(Candidate::from).collect(),
            });
        }
        Ok(members.pop())
    }

    /// Builds a profile from the newest section the member has played.
    fn latest_rating(
        &self,
        id: &str,
        display_name: Option<String>,
    ) -> Result<Option<RatingProfile>, FetchError> {
        let url = format!("{MEMBERS_URL}/{}/sections", form_encode(id));
        let page: Page<Section> = parse_json(PROVIDER, &self.http.get(&url)?)?;

        // Sections arrive newest first.
        let Some(section) = page.items.unwrap_or_default().into_iter().next() else {
            return Ok(None);
        };
        let (Some(date), Some(record)) = (
            section.end_date,
            section
                .rating_records
                .unwrap_or_default()
                .into_iter()
                .next(),
        ) else {
            return Ok(None);
        };
        let Some(rating) = json_rating(PROVIDER, &record.post_rating)? else {
            return Ok(None);
        };

        Ok(Some(RatingProfile {
            provider: PROVIDER,
            player: PlayerIdentity {
                id: id.into(),
                display_name: display_name.unwrap_or_else(|| id.into()),
            },
            ratings: Ratings {
                standard: Some(rating),
                ..Ratings::default()
            },
            extras: BTreeMap::new(),
            metadata: RatingMetadata {
                as_of: Some(date),
                source_url: url,
            },
        }))
    }
}

impl RatingSource for Uscf<'_> {
    fn fetch(&self, player: &str) -> Result<Option<RatingProfile>, FetchError> {
        if !player.is_empty() && player.bytes().all(|b| b.is_ascii_digit()) {
            return self.latest_rating(player, None);
        }
        match self.resolve(player)? {
            Some(member) => {
                let name = member.full_name();
                self.latest_rating(&member.id, Some(name).filter(|n| !n.is_empty()))
            }
            None => Ok(None),
        }
    }
}

impl Member {
    fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
            .trim()
            .to_string()
    }
}

impl From<Member> for Candidate {
    fn from(member: Member) -> Self {
        Self {
            name: member.full_name(),
            id: member.id,
            state: member.state_rep,
        }
    }
}

fn form_encode(text: &str) -> String {
    encode(text).replace("%20", "+")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::fake_http_client::FakeHttpClient;

    const SECTIONS: &str = r#"{"items": [
        {"endDate": "2025-02-01",
         "ratingRecords": [{"postRating": 1850}, {"postRating": 1900}]},
        {"endDate": "2024-12-01", "ratingRecords": [{"postRating": 1800}]}
    ]}"#;

    const DAN: &str =
        r#"{"id": "12663913", "firstName": "Dan", "lastName": "Bock", "stateRep": "NC"}"#;

    #[test]
    fn uses_the_first_record_of_the_newest_section() {
        let http = FakeHttpClient::new(&[Some(SECTIONS)]);

        let profile = Uscf::new(&http).fetch("12345678").unwrap().unwrap();

        let url = "https://ratings-api.uschess.org/api/v1/members/12345678/sections";
        assert_eq!(*http.requests.borrow(), [url]);
        assert_eq!(profile.player.id, "12345678");
        assert_eq!(profile.player.display_name, "12345678");
        assert_eq!(profile.ratings.standard, Some(1850));
        assert_eq!(profile.metadata.as_of.as_deref(), Some("2025-02-01"));
        assert_eq!(profile.metadata.source_url, url);
    }

    #[test]
    fn reads_a_real_sections_payload() {
        let body = include_str!("../../tests/testdata/sections.json");
        let http = FakeHttpClient::new(&[Some(body)]);

        let profile = Uscf::new(&http).fetch("12910923").unwrap();

        assert!(profile.is_some_and(|p| p.ratings.standard.is_some()));
    }

    #[test]
    fn keeps_a_zero_rating() {
        let body =
            r#"{"items": [{"endDate": "2025-02-01", "ratingRecords": [{"postRating": 0}]}]}"#;
        let http = FakeHttpClient::new(&[Some(body)]);

        let profile = Uscf::new(&http).fetch("1").unwrap().unwrap();

        assert_eq!(profile.ratings.standard, Some(0));
    }

    #[test]
    fn returns_none_for_incomplete_section_data() {
        for body in [
            r#"{"success": true}"#,
            r#"{"items": []}"#,
            r#"{"items": [{"ratingRecords": [{"postRating": 1500}]}]}"#,
            r#"{"items": [{"endDate": "2025-02-01"}]}"#,
            r#"{"items": [{"endDate": "2025-02-01", "ratingRecords": []}]}"#,
            r#"{"items": [{"endDate": "2025-02-01", "ratingRecords": [{"preRating": 1400}]}]}"#,
        ] {
            let http = FakeHttpClient::new(&[Some(body)]);

            assert!(Uscf::new(&http).fetch("1").unwrap().is_none(), "{body}");
        }
    }

    #[test]
    fn rejects_a_malformed_response() {
        for body in ["", "This is not JSON"] {
            let http = FakeHttpClient::new(&[Some(body)]);

            let result = Uscf::new(&http).fetch("1");

            assert!(matches!(result, Err(FetchError::InvalidResponse { .. })));
        }
    }

    #[test]
    fn resolves_a_name_before_fetching_sections() {
        let found = format!(r#"{{"items": [{DAN}]}}"#);
        let http = FakeHttpClient::new(&[Some(&found), Some(SECTIONS)]);

        let profile = Uscf::new(&http).fetch("Dan Bock").unwrap().unwrap();

        assert_eq!(profile.player.id, "12663913");
        assert_eq!(profile.player.display_name, "Dan Bock");
        assert_eq!(
            *http.requests.borrow(),
            [
                "https://ratings-api.uschess.org/api/v1/members?Fuzzy=Dan+Bock",
                "https://ratings-api.uschess.org/api/v1/members/12663913/sections",
            ]
        );
    }

    #[test]
    fn returns_none_when_no_name_matches() {
        let http = FakeHttpClient::new(&[Some(r#"{"items": []}"#)]);

        assert!(Uscf::new(&http).fetch("Nobody Findable").unwrap().is_none());
        assert_eq!(http.requests.borrow().len(), 1);
    }

    #[test]
    fn reports_every_candidate_for_an_ambiguous_name() {
        let found = format!(
            r#"{{"items": [{DAN}, {{"id": "13557564", "firstName": "Daniel", "lastName": "Bockelman"}}]}}"#
        );
        let http = FakeHttpClient::new(&[Some(&found)]);

        let result = Uscf::new(&http).fetch("Dan Bock");

        let Err(FetchError::Ambiguous { query, candidates }) = result else {
            panic!("expected an ambiguous match, got {result:?}");
        };
        assert_eq!(query, "Dan Bock");
        assert_eq!(
            candidates,
            [
                Candidate {
                    id: "12663913".into(),
                    name: "Dan Bock".into(),
                    state: Some("NC".into()),
                },
                Candidate {
                    id: "13557564".into(),
                    name: "Daniel Bockelman".into(),
                    state: None,
                },
            ]
        );
        assert_eq!(http.requests.borrow().len(), 1);
    }
}
