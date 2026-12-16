# Chess Rating Overview

## Project Overview
CLI tool that fetches and prints a player's chess rating from USCF, FIDE, Lichess, or Chess.com.

Run: `rating (-u|-l|-c|-f) [player] [-j|-v|--verbose]`

By default the CLI prints one rating value. Pass `-j` or `-v` for JSON, or
`--verbose` for plain text with all ratings and metadata. For USCF (`-u`),
`player` may be a numeric member ID or a name; a name is resolved by fuzzy
search, and multiple matches print the candidate list instead of a rating.

`rating config` prints the active configuration file path and its contents.

## Layout

| Path | Contents |
|---|---|
| `src/main.rs` | composition root for the `rating` binary |
| `src/cli/` | command-line parsing, execution and output formats |
| `src/application/` | the `HttpClient` and `RatingSource` ports |
| `src/adapters/` | the four providers and the `ureq` HTTP client |
| `src/domain/` | models, one per file, and the US Chess rating math |
| `src/config.rs` | the `.env` file of default players |

See [ports_and_adapters.md](ports_and_adapters.md) for the dependency picture.

## Tests

```bash
cargo test               # no network
cargo test -- --ignored  # system tests, see system_tests.md
cargo llvm-cov           # coverage, after `cargo install cargo-llvm-cov`
```

- Unit tests sit beside the code in `#[cfg(test)]` modules; adapter tests use
  `FakeHttpClient`, which replays canned responses.
- `tests/cli.rs` drives the command line end to end with a stub HTTP client.
- `tests/live.rs` runs the built binary against the real services.
- Test data lives in `tests/testdata/`.

## Dependencies

`clap` (arguments), `ureq` (HTTP), `serde` and `serde_json` (JSON), `scraper`
(HTML), `dirs` (configuration directory), `percent-encoding` (URLs) and
`thiserror` (error types). `tempfile` is used by tests only.
