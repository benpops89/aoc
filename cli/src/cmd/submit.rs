use crate::cli::{Day, Part};
use crate::config::Config;
use crate::error::AppError;
use crate::fetch;
use crate::prompt::{self, VerdictKind};

/// Post one answer and report AoC's verdict in its own words. Never retries.
pub fn run(cfg: &Config, day: Day, part: Part, answer: &str) -> Result<(), AppError> {
    let client = fetch::Client::new(
        cfg.aoc_base.clone(),
        cfg.session.clone(),
        cfg.user_agent.clone(),
    );
    let html = client.submit(cfg.year, day, part, answer.trim())?;
    let verdict = prompt::parse_verdict(&html);
    println!("{}", verdict.message);

    match verdict.kind {
        VerdictKind::Correct => {
            if let Some(part_two) = verdict.part_two {
                let path = cfg.prompt_md(day);
                append_part_two(&path, &part_two)?;
                println!("part two saved to {}", path.display());
            }
            println!("run `aoc mentor {}` for updated notes", day.n());
            Ok(())
        }
        VerdictKind::AlreadySolved => Ok(()),
        VerdictKind::Wrong | VerdictKind::TooLow | VerdictKind::TooHigh => {
            Err(AppError::rejected("answer rejected by Advent of Code"))
        }
        VerdictKind::TooSoon => Err(AppError::too_soon(format!(
            "wait {} before answering again",
            verdict.wait.unwrap_or_else(|| "a little".to_string())
        ))),
        VerdictKind::Unknown => Err(AppError::network(
            "AoC's reply was not an answer verdict — check the response by hand",
        )),
    }
}

fn append_part_two(path: &std::path::Path, part_two: &str) -> Result<(), AppError> {
    let mut text = std::fs::read_to_string(path).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(part_two.trim());
    text.push('\n');
    std::fs::write(path, text)
        .map_err(|e| AppError::io(format!("cannot write {}", path.display()), e))
}
