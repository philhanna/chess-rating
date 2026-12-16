//! US Chess adapter.
//!
//! A lookup by member ID takes one request, for the member's rated sections. A
//! lookup by name first searches the members to find the ID.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::parsing::{encode, json_rating, parse_json};
use crate::application::{FetchError, HttpClient, RatingSource};
use crate::domain::{Candidate, PlayerIdentity, Provider, RatingMetadata, RatingProfile, Ratings};

/// The provider this module reports in results and errors.
const PROVIDER: Provider = Provider::Uscf;

/// The root of the member endpoints.
const MEMBERS_URL: &str = "https://ratings-api.uschess.org/api/v1/members";

/// Ratings from the US Chess ratings API. The player may be a member ID or a name.
pub struct Uscf<'a> {
    http: &'a dyn HttpClient,
}

/// The envelope around a list response.
#[derive(Deserialize)]
struct Page<T> {
    items: Option<Vec<T>>,
}

/// A member as returned by a name search.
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

/// One section of a tournament the member played in.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Section {
    end_date: Option<String>,
    rating_records: Option<Vec<RatingRecord>>,
}

/// A rating change resulting from a section.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RatingRecord {
    // The rating after the section. Raw JSON, so that a missing, numeric or
    // text value can all be handled by `json_rating`.
    #[serde(default)]
    post_rating: Value,
}

impl<'a> Uscf<'a> {
    /// Creates a source that makes its requests through `http`.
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

        // Zero or one member remains.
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

        // If the newest section lacks a date or a rating, report nothing rather
        // than fall back to an older, out-of-date one.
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

        // US Chess's rating is reported as the standard category.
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
        // All digits means a member ID; anything else is a name to search for.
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
    /// "First Last", or whichever part is present; empty if neither is.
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

/// Like [`encode`], but with spaces written as `+`.
fn form_encode(text: &str) -> String {
    encode(text).replace("%20", "+")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::fake_http_client::FakeHttpClient;

    /// Two sections, newest first; the newest has two rating records.
    const SECTIONS: &str = r#"{"items": [
        {"endDate": "2025-02-01",
         "ratingRecords": [{"postRating": 1850}, {"postRating": 1900}]},
        {"endDate": "2024-12-01", "ratingRecords": [{"postRating": 1800}]}
    ]}"#;

    /// One member search result.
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
