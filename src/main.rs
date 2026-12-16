//! Composition root for the `rating` command.

use std::io;
use std::process::ExitCode;

use chess_rating::adapters::UreqHttpClient;
use chess_rating::cli::{self, Cli, CliError};
use chess_rating::config;
use clap::Parser;

/// Parses the command line, runs it, and turns the outcome into an exit code.
///
/// Invalid command lines, `--help` and `--version` never get past
/// `Cli::parse`, which prints the message and exits itself.
fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Wires the real adapters (config file, network, standard streams) into the
/// command-line adapter. Tests substitute their own at this same seam.
fn run(cli: &Cli) -> Result<(), CliError> {
    cli::run(
        cli,
        &config::default_path()?,
        &UreqHttpClient::new(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    )
}
