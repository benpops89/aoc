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
        Command::Mentor { day, review } => cmd::mentor::run(&cfg, day, review),
        Command::Sync => cmd::sync::run(&cfg),
        Command::Run { day } => cmd::exec::run(&cfg, day),
        Command::Test { day } => cmd::exec::test(&cfg, day),
        Command::Repl { day } => cmd::exec::repl(&cfg, day),
        Command::Submit { day, part, answer } => cmd::submit::run(&cfg, day, part, &answer),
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
