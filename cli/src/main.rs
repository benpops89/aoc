mod cli;
mod config;
mod error;

use clap::Parser;

#[derive(Parser)]
#[command(name = "aoc", version, about = "Advent of Code harness")]
struct Cli {}

fn main() -> std::process::ExitCode {
    let _ = Cli::parse();
    std::process::ExitCode::SUCCESS
}
