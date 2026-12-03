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
        Command::New { day, ai, force } => cmd::new::run(&cfg, day, ai, force),
        Command::Review { day } => cmd::review::run(&cfg, day),
        Command::Mentor { day, review } => cmd::mentor::run(&cfg, day, review),
        Command::Sync => cmd::sync::run(&cfg),
        Command::Run { day, part } => cmd::exec::run(&cfg, day, part),
        Command::Test { day } => cmd::exec::test(&cfg, day),
        Command::Repl { day } => cmd::exec::repl(&cfg, day),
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
