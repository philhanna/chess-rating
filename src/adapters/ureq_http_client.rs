//! The real network implementation of the HTTP port.

use std::time::Duration;

use ureq::Agent;

use crate::application::{HttpClient, HttpError};

/// Identifies the client honestly: Chess.com answers a made-up browser
/// User-Agent with 403 Forbidden.
const USER_AGENT: &str = "chess-rating-client";

/// The limit on a whole request, from connecting to reading the body.
const TIMEOUT: Duration = Duration::from_secs(30);

/// [`HttpClient`] backed by `ureq`.
pub struct UreqHttpClient {
    /// Holds the configuration and reuses connections between requests.
    agent: Agent,
}

impl UreqHttpClient {
    /// Creates a client with this application's User-Agent and timeout.
    pub fn new() -> Self {
        let config = Agent::config_builder()
            .user_agent(USER_AGENT)
            .timeout_global(Some(TIMEOUT))
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Default for UreqHttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient for UreqHttpClient {
    fn get(&self, url: &str) -> Result<String, HttpError> {
        // `ureq` treats 4xx and 5xx statuses as errors; keep those apart from
        // failures to communicate at all.
        self.agent
            .get(url)
            .call()
            .and_then(|mut response| response.body_mut().read_to_string())
            .map_err(|error| match error {
                ureq::Error::StatusCode(status) => HttpError::Status {
                    status,
                    url: url.into(),
                },
                other => HttpError::Transport {
                    url: url.into(),
                    reason: other.to_string(),
                },
            })
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    /// Serves one canned response and returns the request it received.
    fn serve_once(response: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();

            // Read headers up to the blank line, which is just "\r\n" (2 bytes).
            while reader.read_line(&mut request).unwrap() > 2 {}
            stream.write_all(response.as_bytes()).unwrap();
            request
        });
        (url, server)
    }

    #[test]
    fn returns_the_body_and_sends_the_user_agent() {
        let (url, server) =
            serve_once("HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbody");

        assert_eq!(UreqHttpClient::new().get(&url).unwrap(), "body");
        let request = server.join().unwrap().to_ascii_lowercase();
        assert!(request.contains("user-agent: chess-rating-client"));
    }

    #[test]
    fn reports_an_error_status() {
        let (url, server) =
            serve_once("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");

        let result = UreqHttpClient::new().get(&url);

        assert!(matches!(result, Err(HttpError::Status { status: 404, .. })));
        server.join().unwrap();
    }

    #[test]
    fn reports_a_connection_failure() {
        // Bind then drop, so nothing is listening on the port.
        let address = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();

        let result = UreqHttpClient::new().get(&format!("http://{address}/"));

        assert!(matches!(result, Err(HttpError::Transport { .. })));
    }
}
