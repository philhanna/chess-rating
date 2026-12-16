//! The per-user `.env` file holding default player identifiers.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::domain::Provider;

/// Default player identifiers for each provider.
#[derive(Debug, Default)]
pub struct Config {
    /// Variable name to value. Variables with empty values are left out.
    values: HashMap<String, String>,
}

/// Why the configuration file could not be used.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// The platform reports no per-user configuration directory, typically
    /// because no home directory can be found.
    #[error("cannot determine the configuration directory")]
    NoConfigDirectory,

    /// The file is missing or unreadable, or is not valid UTF-8.
    #[error("cannot read configuration file {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
}

impl Config {
    /// Reads and parses the file at `path`.
    ///
    /// Only an unreadable file is an error; lines that cannot be parsed are
    /// ignored.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        Ok(Self::parse(&read(path)?))
    }

    /// The configured player for `provider`, if any.
    pub fn default_player(&self, provider: Provider) -> Option<&str> {
        self.values.get(Self::key(provider)).map(String::as_str)
    }

    /// The variable naming the default player for `provider`.
    pub fn key(provider: Provider) -> &'static str {
        match provider {
            Provider::Uscf => "USCF_DEFAULT_USER",
            Provider::Lichess => "LICHESS_DEFAULT_USER",
            Provider::ChessCom => "CHESS_DEFAULT_USER",
            Provider::Fide => "FIDE_DEFAULT_USER",
        }
    }

    /// Parses dotenv text. Unquoted values may contain spaces, as in names.
    fn parse(text: &str) -> Self {
        // A variable set more than once keeps its last non-empty value.
        let values = text
            .lines()
            .filter_map(parse_line)
            .filter(|(_, value)| !value.is_empty())
            .collect();
        Self { values }
    }
}

/// The platform's standard location of the configuration file.
pub fn default_path() -> Result<PathBuf, ConfigError> {
    let directory = dirs::config_dir().ok_or(ConfigError::NoConfigDirectory)?;
    Ok(directory.join(env!("CARGO_PKG_NAME")).join(".env"))
}

/// Reads the raw contents of the configuration file.
pub fn read(path: &Path) -> Result<String, ConfigError> {
    fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.into(),
        source,
    })
}

/// Splits one dotenv line into its name and value.
///
/// Returns `None` for comments and for lines without an `=`. An `export `
/// prefix is allowed, so the same file can be sourced by a shell.
fn parse_line(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    let (key, value) = line
        .strip_prefix("export ")
        .unwrap_or(line)
        .split_once('=')?;
    let value = value.trim();

    // A quoted value is taken literally, up to the matching quote; anything
    // after that quote is ignored. An unterminated quote counts as unquoted.
    let quoted = ['"', '\''].into_iter().find_map(|quote| {
        let inner = value.strip_prefix(quote)?;
        inner.split_once(quote).map(|(inner, _)| inner)
    });
    let value = quoted.unwrap_or_else(|| {
        // An unquoted value ends at a comment preceded by whitespace.
        value.split(" #").next().unwrap_or_default().trim_end()
    });

    Some((key.trim().to_string(), value.to_string()))
}

/// Parsing of the dotenv format and loading from disk.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_the_sample_file() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample.env");

        let config = Config::load(&path).unwrap();

        assert_eq!(config.default_player(Provider::Lichess), Some("pehanna"));
        assert_eq!(config.default_player(Provider::Uscf), Some("12910923"));
        assert_eq!(config.default_player(Provider::ChessCom), Some("pehanna7"));
        assert_eq!(config.default_player(Provider::Fide), Some("1503014"));
    }

    #[test]
    fn parses_quotes_comments_and_spaces() {
        let config = Config::parse(
            "# comment\n\
             export LICHESS_DEFAULT_USER = 'a b' # trailing\n\
             USCF_DEFAULT_USER=Dan Bock\n\
             CHESS_DEFAULT_USER=\n\
             FIDE_DEFAULT_USER=\"15#03\"\n",
        );

        assert_eq!(config.default_player(Provider::Lichess), Some("a b"));
        assert_eq!(config.default_player(Provider::Uscf), Some("Dan Bock"));
        assert_eq!(config.default_player(Provider::ChessCom), None);
        assert_eq!(config.default_player(Provider::Fide), Some("15#03"));
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let result = Config::load(Path::new("/nonexistent/.env"));

        assert!(matches!(result, Err(ConfigError::Read { .. })));
    }
}
