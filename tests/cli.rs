//! The command line driven end to end, with canned HTTP responses.

use std::cell::RefCell;
use std::fs;

use chess_rating::application::{HttpClient, HttpError};
use chess_rating::cli::{self, Cli, CliError};
use clap::Parser;
use clap::error::ErrorKind;
use tempfile::TempDir;

/// A configuration file with a default player for every provider.
const CONFIG: &str = "USCF_DEFAULT_USER=111\nLICHESS_DEFAULT_USER=lichess-default\n\
    CHESS_DEFAULT_USER=chess-default\nFIDE_DEFAULT_USER=222\n";

/// A Lichess response with a distinct rating in each category.
const LICHESS: &str = r#"{"id": "pehanna", "username": "pehanna", "perfs": {
    "classical": {"games": 1, "rating": 1500}, "rapid": {"games": 1, "rating": 1450},
    "blitz": {"games": 1, "rating": 1400}, "bullet": {"games": 1, "rating": 1350},
    "correspondence": {"games": 1, "rating": 1300}, "puzzle": {"games": 1, "rating": 2000}}}"#;

/// Answers every request with the same body, or fails it.
struct StubHttp {
    /// The body to return; `None` makes every request a 404.
    body: Option<&'static str>,

    /// The URLs requested, in order.
    requests: RefCell<Vec<String>>,
}

impl HttpClient for StubHttp {
    fn get(&self, url: &str) -> Result<String, HttpError> {
        self.requests.borrow_mut().push(url.into());
        self.body
            .map(String::from)
            .ok_or_else(|| HttpError::Status {
                status: 404,
                url: url.into(),
            })
    }
}

/// Everything observable about one run of the command line.
struct Outcome {
    result: Result<(), CliError>,
    out: String,
    err: String,
    requests: Vec<String>,
}

/// Runs `rating` with `args` in a temporary directory. A `config` of `None`
/// means there is no configuration file.
fn run(args: &[&str], config: Option<&str>, body: Option<&'static str>) -> Outcome {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join(".env");
    if let Some(config) = config {
        fs::write(&path, config).unwrap();
    }
    let cli = Cli::try_parse_from([&["rating"], args].concat()).unwrap();
    let http = StubHttp {
        body,
        requests: RefCell::default(),
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let result = cli::run(&cli, &path, &http, &mut out, &mut err);

    Outcome {
        result,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
        requests: http.requests.into_inner(),
    }
}

#[test]
fn prints_the_selected_rating() {
    for (option, expected) in [
        (None, "1500\n"),
        (Some("--standard"), "1500\n"),
        (Some("--rapid"), "1450\n"),
        (Some("--blitz"), "1400\n"),
        (Some("--bullet"), "1350\n"),
        (Some("--correspondence"), "1300\n"),
    ] {
        let args: Vec<&str> = ["-l"].into_iter().chain(option).collect();

        assert_eq!(run(&args, Some(CONFIG), Some(LICHESS)).out, expected);
    }
}

#[test]
fn chess_com_defaults_to_rapid() {
    let body = r#"{"chess_rapid": {"last": {"rating": 1200}}}"#;

    assert_eq!(run(&["-c"], Some(CONFIG), Some(body)).out, "1200\n");
    assert_eq!(
        run(&["-c", "--bullet"], Some(CONFIG), Some(body)).out,
        "Not rated\n"
    );
}

#[test]
fn uses_the_configured_player_unless_one_is_given() {
    let configured = run(&["-c"], Some(CONFIG), None);
    let given = run(&["-c", "someone"], Some(CONFIG), None);

    assert!(configured.requests[0].contains("/chess-default/"));
    assert!(given.requests[0].contains("/someone/"));
}

#[test]
fn renders_json() {
    // `-v` is an alias for JSON output, not short for `--verbose`.
    for flag in ["-j", "-v", "--json"] {
        let outcome = run(&["-l", flag], Some(CONFIG), Some(LICHESS));

        let json: serde_json::Value = serde_json::from_str(&outcome.out).unwrap();
        assert_eq!(json["provider"], "lichess");
        assert_eq!(json["player"]["id"], "pehanna");
        assert_eq!(json["ratings"]["standard"], 1500);
        assert_eq!(json["extras"]["puzzle"], 2000);
        assert!(json["metadata"]["as_of"].is_null());
        assert!(outcome.out.starts_with("{\n    \"provider\""));
    }
}

#[test]
fn renders_verbose_text() {
    let outcome = run(&["-l", "--verbose"], Some(CONFIG), Some(LICHESS));

    assert_eq!(
        outcome.out,
        "provider=lichess\nplayer_id=pehanna\ndisplay_name=pehanna\nstandard=1500\n\
         rapid=1450\nblitz=1400\nbullet=1350\ncorrespondence=1300\npuzzle=2000\n\
         source_url=https://lichess.org/api/user/lichess-default\n"
    );
}

#[test]
fn a_failed_request_reports_no_ratings() {
    let outcome = run(&["-f"], Some(CONFIG), None);

    assert!(outcome.result.is_ok());
    assert_eq!(outcome.out, "No ratings found for \"222\"\n");
    assert!(outcome.err.starts_with("Error: HTTP status 404"));
}

#[test]
fn lists_the_candidates_for_an_ambiguous_name() {
    let body = r#"{"items": [
        {"id": "1", "firstName": "Dan", "lastName": "Bock", "stateRep": "NC"},
        {"id": "2", "firstName": "Daniel", "lastName": "Bockelman"}]}"#;

    let outcome = run(&["-u", "Dan Bock"], Some(CONFIG), Some(body));

    assert_eq!(
        outcome.out,
        "Multiple USCF members match \"Dan Bock\":\n  1\tDan Bock\tNC\n  \
         2\tDaniel Bockelman\tNone\nRerun with -u <id> using one of the IDs above.\n"
    );
}

#[test]
fn needs_a_player_from_somewhere() {
    let outcome = run(&["-u"], Some(""), None);

    assert!(matches!(
        outcome.result,
        Err(CliError::NoPlayer("USCF_DEFAULT_USER"))
    ));
}

#[test]
fn needs_a_configuration_file() {
    let outcome = run(&["-u", "1"], None, None);

    assert!(matches!(outcome.result, Err(CliError::Config(_))));
}

#[test]
fn config_prints_the_path_and_contents() {
    let outcome = run(&["config"], Some("USCF_DEFAULT_USER=sample"), None);

    let mut lines = outcome.out.lines();
    assert!(lines.next().unwrap().ends_with(".env"));
    assert_eq!(lines.collect::<Vec<_>>(), ["USCF_DEFAULT_USER=sample"]);
    assert!(outcome.out.ends_with('\n'));
}

#[test]
fn rejects_invalid_command_lines() {
    for (args, kind) in [
        (&["rating"][..], ErrorKind::MissingRequiredArgument),
        (&["rating", "-u", "-l"], ErrorKind::ArgumentConflict),
        (
            &["rating", "-u", "--rapid", "--blitz"],
            ErrorKind::ArgumentConflict,
        ),
        (&["rating", "-u", "--invalid"], ErrorKind::UnknownArgument),
    ] {
        let error = Cli::try_parse_from(args).unwrap_err();

        assert_eq!(error.kind(), kind, "{args:?}");
    }
}
