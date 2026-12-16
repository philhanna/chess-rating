//! The command-line driving adapter.

mod args;
mod render;

use std::io::{self, Write};
use std::path::Path;

use thiserror::Error;

pub use args::Cli;
use args::Command;

use crate::adapters::rating_source;
use crate::application::{FetchError, HttpClient};
use crate::config::{self, Config, ConfigError};
use crate::domain::{Candidate, Provider};

#[derive(Debug, Error)]
pub enum CliError {
    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error("no player given and {0} is not set in the configuration file")]
    NoPlayer(&'static str),

    #[error(transparent)]
    Fetch(#[from] FetchError),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Io(#[from] io::Error),
}

/// Executes a parsed command line, writing results to `out` and warnings to `err`.
///
/// An unreachable or unknown player is not a failure: it is reported as having
/// no ratings.
pub fn run(
    cli: &Cli,
    config_path: &Path,
    http: &dyn HttpClient,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), CliError> {
    if let Some(Command::Config) = cli.command {
        return show_config(config_path, out);
    }

    let provider = cli.provider();
    let config = Config::load(config_path)?;
    let player = cli
        .player
        .as_deref()
        .filter(|player| !player.is_empty())
        .or_else(|| config.default_player(provider))
        .ok_or(CliError::NoPlayer(Config::key(provider)))?;

    let profile = match rating_source(provider, http).fetch(player) {
        Ok(profile) => profile,
        Err(FetchError::Http(error)) => {
            writeln!(err, "Error: {error}")?;
            None
        }
        Err(FetchError::Ambiguous { query, candidates }) => {
            return list_candidates(provider, &query, &candidates, out);
        }
        Err(error) => return Err(error.into()),
    };

    match profile {
        None => writeln!(out, "No ratings found for \"{player}\"")?,
        Some(profile) if cli.json => writeln!(out, "{}", render::json(&profile)?)?,
        Some(profile) if cli.verbose => writeln!(out, "{}", render::text(&profile))?,
        Some(profile) => {
            let category = cli.category().unwrap_or(provider.default_category());
            writeln!(out, "{}", render::rating(profile.ratings.get(category)))?;
        }
    }
    Ok(())
}

/// Prints the configuration file's path and contents.
fn show_config(path: &Path, out: &mut dyn Write) -> Result<(), CliError> {
    let contents = config::read(path)?;
    writeln!(out, "{}", path.display())?;
    write!(out, "{contents}")?;
    if !contents.is_empty() && !contents.ends_with('\n') {
        writeln!(out)?;
    }
    Ok(())
}

fn list_candidates(
    provider: Provider,
    query: &str,
    candidates: &[Candidate],
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let name = provider.id().to_uppercase();
    writeln!(out, "Multiple {name} members match \"{query}\":")?;
    for candidate in candidates {
        let state = candidate.state.as_deref().unwrap_or("None");
        writeln!(out, "  {}\t{}\t{state}", candidate.id, candidate.name)?;
    }
    writeln!(out, "Rerun with -u <id> using one of the IDs above.")?;
    Ok(())
}
