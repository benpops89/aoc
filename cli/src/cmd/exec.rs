use crate::cli::{Day, Lang, Part};
use crate::config::Config;
use crate::error::AppError;
use crate::runner::{self, Task};

pub fn run(cfg: &Config, day: Day, part: Part) -> Result<(), AppError> {
    ensure_source(cfg, day)?;
    execute(cfg, day, Task::Run, part)
}

pub fn test(cfg: &Config, day: Day) -> Result<(), AppError> {
    ensure_source(cfg, day)?;
    execute(cfg, day, Task::Test, Part::One)?;
    let prompt = cfg.prompt_md(day);
    if let Ok(markdown) = std::fs::read_to_string(&prompt) {
        if crate::prompt::part_count(&markdown) == 1 {
            eprintln!(
                "tests pass — if AoC accepted Part 1, run `aoc new {}` for Part Two",
                day.n()
            );
        }
    }
    Ok(())
}

pub fn repl(cfg: &Config, day: Day) -> Result<(), AppError> {
    ensure_source(cfg, day)?;
    for invocation in runner::repl_invocations(cfg.lang, &cfg.kt_dir(), &cfg.py_dir(), day) {
        let code = runner::exec(&invocation)?;
        if code != 0 {
            return Err(AppError::child(code));
        }
    }
    Ok(())
}

/// The guard: never spawn a build tool for a day that has no source file.
fn ensure_source(cfg: &Config, day: Day) -> Result<(), AppError> {
    let path = match cfg.lang {
        Lang::Kt => cfg
            .kt_dir()
            .join("src/main/kotlin")
            .join(format!("Day{}.kt", day.dd())),
        Lang::Py => cfg.py_dir().join(format!("day{}.py", day.dd())),
    };
    if path.is_file() {
        Ok(())
    } else {
        Err(AppError::usage(format!(
            "no {} — run `aoc new {}` first",
            path.file_name().unwrap_or_default().to_string_lossy(),
            day.n()
        )))
    }
}

/// Stream the child's output and keep its exit code.
fn execute(cfg: &Config, day: Day, task: Task, part: Part) -> Result<(), AppError> {
    let invocation = runner::invocation(task, cfg.lang, &cfg.kt_dir(), &cfg.py_dir(), day, part);
    let code = runner::exec(&invocation)?;
    if code == 0 { Ok(()) } else { Err(AppError::child(code)) }
}
