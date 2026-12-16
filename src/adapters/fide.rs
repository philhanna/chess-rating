//! FIDE adapter. FIDE has no public ratings API, so the profile page is scraped.

use std::collections::BTreeMap;

use scraper::{ElementRef, Html, Selector};

use super::parsing::{encode, invalid, snake_case, text_rating};
use crate::application::{FetchError, HttpClient, RatingSource};
use crate::domain::{PlayerIdentity, Provider, RatingMetadata, RatingProfile, Ratings};

/// The provider this module reports in results and errors.
const PROVIDER: Provider = Provider::Fide;

/// Ratings scraped from the public FIDE profile page.
pub struct Fide<'a> {
    http: &'a dyn HttpClient,
}

impl<'a> Fide<'a> {
    /// Creates a source that makes its requests through `http`.
    pub fn new(http: &'a dyn HttpClient) -> Self {
        Self { http }
    }
}

impl RatingSource for Fide<'_> {
    fn fetch(&self, player: &str) -> Result<Option<RatingProfile>, FetchError> {
        let url = format!("https://ratings.fide.com/profile/{}", encode(player));
        let page = Html::parse_document(&self.http.get(&url)?);
        let root = page.root_element();

        // A page without a player heading is not a player profile.
        let Some(display_name) = first(root, "div.profile-container")
            .and_then(|container| first(container, "h1.player-title"))
            .map(text)
        else {
            return Ok(None);
        };

        // Fail loudly, rather than report partial data, if the layout changes.
        let section = first(root, "div.profile-section")
            .ok_or_else(|| invalid(PROVIDER, "profile section not found"))?;

        // Move the canonical categories out of the map; whatever remains is extra.
        let mut extras = card_ratings(section)?;
        let mut take = |name| extras.remove(name).flatten();
        let ratings = Ratings {
            standard: take("standard"),
            rapid: take("rapid"),
            blitz: take("blitz"),
            bullet: take("bullet"),
            correspondence: take("correspondence"),
        };

        Ok(Some(RatingProfile {
            provider: PROVIDER,
            player: PlayerIdentity {
                id: player.into(),
                display_name,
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

/// The first descendant of `element` matching the CSS selector.
fn first<'a>(element: ElementRef<'a>, css: &str) -> Option<ElementRef<'a>> {
    element.select(&selector(css)).next()
}

/// All the text inside `element`, without surrounding whitespace.
fn text(element: ElementRef<'_>) -> String {
    element.text().collect::<String>().trim().to_string()
}

/// Reads the rating cards, keyed by snake_case category name.
fn card_ratings(section: ElementRef<'_>) -> Result<BTreeMap<String, Option<u32>>, FetchError> {
    let Some(games) = first(section, "div.profile-games") else {
        return Ok(BTreeMap::new());
    };
    let paragraph = selector("p");

    // Only the direct `div` children of the container are cards.
    games
        .child_elements()
        .filter(|child| child.value().name() == "div")
        .map(|card| {
            // Each card holds the rating followed by the category label.
            let mut paragraphs = card.select(&paragraph).map(text);
            match (paragraphs.next(), paragraphs.next()) {
                (Some(rating), Some(category)) => {
                    Ok((snake_case(&category), text_rating(PROVIDER, &rating)?))
                }
                _ => Err(invalid(PROVIDER, "rating card is missing a value or label")),
            }
        })
        .collect()
}

/// Compiles a CSS selector. Panics if it is invalid, so pass only literals.
fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("selectors are valid literals")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::fake_http_client::FakeHttpClient;

    /// The part of a profile page that identifies the player.
    const HEADING: &str = r#"<div class="profile-container">
        <h1 class="player-title"> Magnus Carlsen </h1></div>"#;

    /// Looks up a player against a canned page.
    fn fetch(body: &str) -> Result<Option<RatingProfile>, FetchError> {
        Fide::new(&FakeHttpClient::new(&[Some(body)])).fetch("1503014")
    }

    /// A minimal profile page containing the given rating cards.
    fn page(cards: &str) -> String {
        format!(
            r#"{HEADING}<div class="profile-section">
               <div class="profile-games">{cards}</div></div>"#
        )
    }

    #[test]
    fn scrapes_the_name_and_rating_cards() {
        let body = page(
            "<div><p>2835</p><p>Standard</p></div>
             <div><p>2810</p><p>Rapid</p></div>
             <div><p>Not rated</p><p>Blitz</p></div>
             <div><p>2400</p><p>Bullet Arena</p></div>",
        );

        let profile = fetch(&body).unwrap().unwrap();

        assert_eq!(profile.player.id, "1503014");
        assert_eq!(profile.player.display_name, "Magnus Carlsen");
        assert_eq!(
            profile.ratings,
            Ratings {
                standard: Some(2835),
                rapid: Some(2810),
                ..Ratings::default()
            }
        );
        assert_eq!(
            profile.extras,
            BTreeMap::from([("bullet_arena".into(), Some(2400))])
        );
        assert_eq!(
            profile.metadata.source_url,
            "https://ratings.fide.com/profile/1503014"
        );
    }

    #[test]
    fn returns_none_without_a_player_heading() {
        let no_container = r#"<div class="profile-section"></div>"#;
        let no_title = r#"<div class="profile-container"></div>"#;

        assert!(fetch(no_container).unwrap().is_none());
        assert!(fetch(no_title).unwrap().is_none());
    }

    #[test]
    fn accepts_a_profile_without_rating_cards() {
        let body = format!(r#"{HEADING}<div class="profile-section"></div>"#);

        let profile = fetch(&body).unwrap().unwrap();

        assert_eq!(profile.ratings, Ratings::default());
        assert!(profile.extras.is_empty());
    }

    #[test]
    fn rejects_an_unexpected_layout() {
        // A heading with no profile section, and a card with no label.
        for body in [HEADING.to_string(), page("<div><p>2835</p></div>")] {
            assert!(matches!(
                fetch(&body),
                Err(FetchError::InvalidResponse { .. })
            ));
        }
    }
}
