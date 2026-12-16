//! Implementations of the ports: HTTP transport and the rating providers.

mod chess_com;
mod fide;
mod lichess;
mod parsing;
mod ureq_http_client;
mod uscf;

#[cfg(test)]
mod fake_http_client;

pub use chess_com::ChessCom;
pub use fide::Fide;
pub use lichess::Lichess;
pub use ureq_http_client::UreqHttpClient;
pub use uscf::Uscf;

use crate::application::{HttpClient, RatingSource};
use crate::domain::Provider;

/// Returns the rating source for `provider`.
pub fn rating_source<'a>(
    provider: Provider,
    http: &'a dyn HttpClient,
) -> Box<dyn RatingSource + 'a> {
    match provider {
        Provider::Uscf => Box::new(Uscf::new(http)),
        Provider::Lichess => Box::new(Lichess::new(http)),
        Provider::ChessCom => Box::new(ChessCom::new(http)),
        Provider::Fide => Box::new(Fide::new(http)),
    }
}
