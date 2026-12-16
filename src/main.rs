//! Composition root for the `rating` command.

use std::io;
use std::process::ExitCode;

use chess_rating::adapters::UreqHttpClient;
use chess_rating::cli::{self, Cli, CliError};
use chess_rating::config;
use clap::Parser;

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> Result<(), CliError> {
    cli::run(
        cli,
        &config::default_path()?,
        &UreqHttpClient::new(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    )
}
