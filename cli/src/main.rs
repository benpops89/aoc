use std::process::ExitCode;

use clap::Parser;

use aoc::cli::{Cli, Command};
use aoc::cmd;
use aoc::config::Config;
use aoc::error::AppError;

fn run() -> Result<(), AppError> {
    let cli = Cli::parse();
    let cwd = std::env::current_dir()
        .map_err(|e| AppError::io("cannot read the working directory", e))?;
    let cfg = Config::resolve(&cli.global, &cwd, &|k| std::env::var(k).ok())?;
    match cli.command {
        Command::New { day, no_ai } => cmd::new::run(&cfg, day, no_ai),
        Command::Run { .. }
        | Command::Test { .. }
        | Command::Repl { .. }
        | Command::Submit { .. }
        | Command::Mentor { .. }
        | Command::Sync => Ok(()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("aoc: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}
