//! The command-line syntax.
//!
//! Note that clap turns `///` comments on arguments and subcommands into help
//! text, so notes meant only for developers use `//`.

use clap::{ArgAction, Args, Parser, Subcommand};

use crate::domain::{Category, Provider};

// The parsed command line. The `command` attribute below lets `rating config`
// stand alone, without the provider flag that a lookup requires.
/// Fetches and prints a player's chess rating from USCF, FIDE, Lichess, or Chess.com.
#[derive(Debug, Parser)]
#[command(
    name = "rating",
    version,
    args_conflicts_with_subcommands = true,
    subcommand_negates_reqs = true,
    disable_help_subcommand = true
)]
pub struct Cli {
    // Present only for subcommands; a plain lookup has none.
    #[command(subcommand)]
    pub(super) command: Option<Command>,

    /// The player's ID or name
    pub(super) player: Option<String>,

    /// Create JSON output
    #[arg(
        short,
        long,
        visible_short_alias = 'v',
        action = ArgAction::SetTrue,
        overrides_with = "json"
    )]
    pub(super) json: bool,

    /// Print every rating and its metadata as plain text
    #[arg(long)]
    pub(super) verbose: bool,

    // Which rating to print: at most one of these.
    #[command(flatten)]
    category: CategoryFlags,

    // Where to look: exactly one of these.
    #[command(flatten)]
    provider: ProviderFlags,
}

#[derive(Debug, Subcommand)]
pub(super) enum Command {
    /// Print the active configuration file path and its contents
    Config,
}

// Mutually exclusive switches for the rating category.
#[derive(Debug, Args)]
#[group(multiple = false)]
struct CategoryFlags {
    /// Use the standard rating (default except for Chess.com)
    #[arg(long)]
    standard: bool,

    /// Use the rapid rating (default for Chess.com)
    #[arg(long)]
    rapid: bool,

    /// Use the blitz rating
    #[arg(long)]
    blitz: bool,

    /// Use the bullet rating
    #[arg(long)]
    bullet: bool,

    /// Use the correspondence rating
    #[arg(long)]
    correspondence: bool,
}

// Mutually exclusive, mandatory switches for the provider.
#[derive(Debug, Args)]
#[group(required = true, multiple = false)]
struct ProviderFlags {
    /// Use USCF platform
    #[arg(short, long)]
    uscf: bool,

    /// Use Lichess platform
    #[arg(short, long)]
    lichess: bool,

    /// Use chess.com platform
    #[arg(short, long)]
    chess: bool,

    /// Use FIDE platform
    #[arg(short, long)]
    fide: bool,
}

impl Cli {
    /// The chosen provider. Clap guarantees one unless a subcommand was given.
    pub(super) fn provider(&self) -> Provider {
        let flags = &self.provider;
        if flags.lichess {
            Provider::Lichess
        } else if flags.chess {
            Provider::ChessCom
        } else if flags.fide {
            Provider::Fide
        } else {
            Provider::Uscf
        }
    }

    /// The explicitly chosen category, if any.
    pub(super) fn category(&self) -> Option<Category> {
        let flags = &self.category;
        let chosen = [
            flags.standard,
            flags.rapid,
            flags.blitz,
            flags.bullet,
            flags.correspondence,
        ];

        // `chosen` is listed in the same order as `Category::ALL`.
        Category::ALL
            .into_iter()
            .zip(chosen)
            .find_map(|(category, chosen)| chosen.then_some(category))
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    // Clap checks for conflicting or malformed definitions.
    #[test]
    fn definition_is_consistent() {
        Cli::command().debug_assert();
    }
}
