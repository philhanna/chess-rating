//! The ports through which the application reaches the outside world.

mod http_client;
mod rating_source;

pub use http_client::{HttpClient, HttpError};
pub use rating_source::{FetchError, RatingSource};
