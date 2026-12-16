//! A test double for the HTTP port, so adapter tests need no network.

use std::cell::RefCell;

use crate::application::{HttpClient, HttpError};

/// Replays canned responses in order and records the requested URLs.
pub(crate) struct FakeHttpClient {
    // Stored in reverse, so that `pop` yields them in the order given. The
    // `RefCell`s allow mutation through the `&self` that `get` receives.
    responses: RefCell<Vec<Option<String>>>,

    /// Every URL requested so far, oldest first.
    pub(crate) requests: RefCell<Vec<String>>,
}

impl FakeHttpClient {
    /// A `None` response, or running out of responses, is a 404.
    pub(crate) fn new(responses: &[Option<&str>]) -> Self {
        Self {
            responses: RefCell::new(
                responses
                    .iter()
                    .rev()
                    .map(|r| r.map(String::from))
                    .collect(),
            ),
            requests: RefCell::default(),
        }
    }
}

impl HttpClient for FakeHttpClient {
    fn get(&self, url: &str) -> Result<String, HttpError> {
        self.requests.borrow_mut().push(url.into());
        self.responses
            .borrow_mut()
            .pop()
            .flatten()
            .ok_or_else(|| HttpError::Status {
                status: 404,
                url: url.into(),
            })
    }
}
