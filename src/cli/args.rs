use clap::{ArgAction, Args, Parser, Subcommand};

use crate::domain::{Category, Provider};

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

    #[command(flatten)]
    category: CategoryFlags,

    #[command(flatten)]
    provider: ProviderFlags,
}

#[derive(Debug, Subcommand)]
pub(super) enum Command {
    /// Print the active configuration file path and its contents
    Config,
}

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

    #[test]
    fn definition_is_consistent() {
        Cli::command().debug_assert();
    }
}
