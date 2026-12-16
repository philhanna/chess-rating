# System Tests

System tests live in `tests/live.rs`. They run the built `rating` binary and make
real network calls, so they are marked `#[ignore]` and skipped by default.

## Running tests

```bash
cargo test                        # unit and CLI tests only
cargo test -- --ignored           # system tests only
cargo test -- --include-ignored   # everything
```

They need a configuration file at the usual location (see the README).

## What they cover

| Test | Checks |
|---|---|
| `unknown_players_have_no_ratings` | an unknown player on USCF, Lichess and Chess.com |
| `known_players_are_found` | one real profile on each of the four platforms |

Argument handling, `rating config`, output formats and USCF name resolution are
covered without the network by `tests/cli.rs` and the adapter unit tests.
