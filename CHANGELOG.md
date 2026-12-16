# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]
- Rewrote the application in Rust; build and install it with Cargo instead of pip.
- Added `--version`.
- Added a 30-second timeout to HTTP requests.
- Replaced Python tracebacks with one-line error messages.
- Sorted the `extras` keys in JSON output.
- Changed the default configuration location on Windows to `%APPDATA%\chess-rating\.env`, as the README describes.
- Removed `rating.bat`, the coverage scripts and `python -m rating`.

## [1.12.0] - 2026-12-05
- Fixed Chess.com requests failing with 403 Forbidden by sending a plain `User-Agent`.
- Changed `-v` to be an alias for `--json`; use `--verbose` for plain-text output with additional metadata.
- Documented how to run Docker Compose from another directory.

## [1.11.0] - 2026-09-06
- Added cross-platform Docker support.
- Removed SQLite rating-history logging and the `rating history` command.
- Removed the Matplotlib and NumPy runtime dependencies.
- Removed the nightly history-collection script.

## [1.10.0] - 2026-09-01
- Added a `rating history` command to report a player's logged ratings over time.
- Added a `--graph` option to plot rating history as a line chart, and made the line graph the default output mode.
- Used the standard rating-selector flags for rating history instead of `--category`.
- Defaulted rating history graph output to the system temp directory, popping it up in a window when a display is available.
- Added a hover tooltip with date and rating on the history graph.
- Added a nightly `fetch-all-providers` script for cron.

## [1.9.0] - 2026-08-31
- Read the SQLite database path from `DBFILE` in the active `.env` file.
- Synced README and docs with current CLI behavior and fixed the stale `ratings.db` path.

## [1.8.0] - 2026-08-18
- Added CLI rating type selectors.
- Defaulted Chess.com output to rapid rating.
- Changed rating database location.
- Skipped logging a snapshot when ratings are unchanged.
- Added a plan for running the project in the browser via Pyodide.

## [1.7.0] - 2026-07-24
- Added Windows support, including a `rating.bat` launcher script.
- Switched configuration loading to `python-dotenv`.
- Allowed looking up USCF ratings by user name instead of requiring a USCF ID.
- Added a SQLite adapter for logging rating profiles.
- Updated architecture, overview, and system test documentation to reflect current CLI behavior.
- Updated project packaging metadata and removed unused imports.

## [1.6.0] - 2026-05-27
- Added a primary rating key to normalized rating profiles and updated the CLI to print the primary rating.
- Added a verbose flag to the CLI, with output suppressed by default.
- Removed the `--version` CLI option.
- Dropped database support.
- Cleaned up outdated planning documents and refreshed README/architecture docs.

## [1.5.0] - 2026-03-31
- Added `rating config` to print the active configuration file path and its contents.
- Require an explicit source flag (`--uscf`, `--lichess`, `--chess`, or `--fide`) for rating lookups instead of defaulting to USCF.
- Changed plain-text output from pipe-delimited fields to newline-separated `key=value` lines and omitted unrated canonical categories.
- Hardened the USCF adapter so incomplete or missing section data returns no profile instead of raising parsing errors.
- Expanded tests and README documentation for the new CLI commands, configuration behavior, and output format.

## [1.3.0] - 2026-03-29
- Normalized all four rating-source adapters to return a shared domain schema with canonical rating categories, provider metadata, and provider-specific extras.
- Added the new `rating.domain` package to hold normalized rating models and helper functions.
- Updated the CLI to render both plain text and JSON from normalized rating profiles instead of provider-specific pipe strings.
- Revised adapter tests to validate the normalized schema across USCF, FIDE, Lichess, and Chess.com.

## [1.2.0] - 2026-03-29

- Added the packaged `rating` CLI entry point with `--version` and JSON output support.
- Organized project documentation under `docs/`, including architecture and USCF helper references.
- Moved pytest and dependency configuration into `pyproject.toml`.
- Added `CHANGELOG.md` and the MIT `LICENSE`.
- Improved internal documentation in the CLI and configuration loader modules.

## [0.1.0] - Initial release

- Initial CLI support for fetching chess ratings from USCF, FIDE, Lichess, and Chess.com.
- Hexagonal project structure with platform adapters and HTTP abstraction.
- Automated tests for adapters and configuration loading.
