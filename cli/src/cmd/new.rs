use std::path::Path;

use crate::gradle;
use crate::cli::Day;
use crate::config::Config;
use crate::error::AppError;
use crate::fetch;
use crate::mentor;
use crate::prompt;
use crate::render::{self, Ctx};

/// Scaffold the day, then fetch what AoC has. Scaffolding happens first, so a network
/// failure never leaves a half-created day; the exit code reports whether the day is
/// usable, not how much work was attempted.
pub fn run(cfg: &Config, day: Day, ai: bool, force: bool) -> Result<(), AppError> {
    let ctx = Ctx::new(cfg.year, day);
    let input_dir = cfg.input_dir(day);
    std::fs::create_dir_all(&input_dir)
        .map_err(|e| AppError::io(format!("cannot create {}", input_dir.display()), e))?;
    let sample = cfg.sample_txt(day);
    if is_blank(&sample) {
        write(&sample, "")?;
    }

    let scaffold = render::scaffold(&cfg.root, &ctx, force)?;
    let days = gradle::discover(&cfg.kt_dir())?;
    gradle::write(&cfg.kt_dir(), &days)?;
    println!(
        "day {}: {} file(s) created, {} replaced, {} already there",
        day.dd(),
        scaffold.created.len(),
        scaffold.replaced.len(),
        scaffold.skipped.len()
    );
    for path in &scaffold.replaced {
        println!(
            "replaced {}",
            path.strip_prefix(&cfg.root).unwrap_or(path).display()
        );
    }

    let mut input_failure: Option<AppError> = None;
    let mut page_failure: Option<AppError> = None;
    if !cfg.offline {
        let client = fetch::Client::new(
            cfg.aoc_base.clone(),
            cfg.session.clone(),
            cfg.user_agent.clone(),
        );
        if is_blank(&cfg.input_txt(day)) {
            match client.input(cfg.year, day) {
                Ok(text) => write(&cfg.input_txt(day), &text)?,
                Err(err) => input_failure = Some(err),
            }
        }
        // The page is public, so it is fetched even when the input call failed.
        {
            match client.page(cfg.year, day) {
                Ok(html) => {
                    let markdown = prompt::to_prompt_md(&html);
                    write(&cfg.prompt_md(day), &markdown)?;
                    let answers = prompt::sample_answers(&html);
                    let blocks = prompt::code_blocks(&html);
                    let part1 = answers.first().cloned().flatten();
                    let part2 = answers.get(1).cloned().flatten();
                    if let (Some(first), Some(second)) = (
                        blocks.first().cloned().flatten(),
                        blocks.get(1).cloned().flatten(),
                    ) {
                        if first != second {
                            write(&cfg.input_dir(day).join("sample2.txt"), &second)?;
                            println!("sample2.txt written: AoC shows a different sample for Part Two");
                        }
                    }
                    if part1.is_some() || part2.is_some() {
                        let seeded = Ctx::with_answers(
                            cfg.year,
                            day,
                            part1.clone(),
                            part2.clone(),
                        );
                        let written = render::apply_answer(&cfg.root, &seeded)?;
                        for path in &written {
                            println!(
                                "expected sample answers written into {}",
                                path.strip_prefix(&cfg.root).unwrap_or(path).display()
                            );
                        }
                        if written.is_empty() {
                            if let Some(answer) = &part2 {
                                println!(
                                    "Part Two sample answer is {answer} — add it to the day's test yourself"
                                );
                            }
                        }
                    }
                    let parts = prompt::to_markdown_parts(&html).len();
                    if parts >= 2 {
                        println!("Part Two unlocked — prompt.md updated");
                    } else {
                        println!("Part One only — AoC hasn't accepted Part 1 yet");
                    }
                    if is_blank(&sample) {
                        if let Some(block) = prompt::first_code_block(&html) {
                            write(&sample, &block)?;
                            println!("sample.txt auto-extracted from the puzzle — check it");
                        }
                    }
                }
                Err(err) => page_failure = Some(err),
            }
        }
    }

    if !cfg.offline && ai && !is_blank(&cfg.prompt_md(day)) {
        let prompt_md = std::fs::read_to_string(cfg.prompt_md(day))
            .map_err(|e| AppError::io("cannot read prompt.md", e))?;
        match mentor::ask(cfg, &prompt_md, None) {
            Ok(Some(body)) => {
                let now = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
                let md = mentor::with_header(cfg.year, day, cfg.lang, &cfg.llm.model, &now, &body);
                let path = cfg.mentor_md(day);
                crate::cmd::write_note(&path, &md)?;
                println!("mentor: {}", path.display());
            }
            Ok(None) => {}
            Err(err) => eprintln!("aoc: mentor failed — {err}"),
        }
    }

    if !cfg.offline {
        let unusable = is_blank(&cfg.input_txt(day)) || is_blank(&cfg.prompt_md(day));
        if unusable {
            // Prefer the input error: it names what to fix (the session), not the symptom.
            return Err(input_failure.or(page_failure).unwrap_or_else(|| {
                AppError::network(format!(
                    "day {} is not usable — no input.txt or prompt.md",
                    day.n()
                ))
            }));
        }
        if let Some(err) = input_failure.or(page_failure) {
            eprintln!("aoc: warning: {err} (day {} already has its files)", day.n());
        }
    }
    Ok(())
}

/// Missing, empty, or only whitespace.
fn is_blank(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .map(|text| text.trim().is_empty())
        .unwrap_or(true)
}

fn write(path: &Path, content: &str) -> Result<(), AppError> {
    std::fs::write(path, content)
        .map_err(|e| AppError::io(format!("cannot write {}", path.display()), e))
}
