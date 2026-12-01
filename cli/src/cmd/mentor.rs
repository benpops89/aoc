use crate::cli::{Day, Lang};
use crate::config::Config;
use crate::error::AppError;
use crate::mentor;

/// Re-run the mentor against an existing prompt, optionally reviewing the solution.
pub fn run(cfg: &Config, day: Day, review: bool) -> Result<(), AppError> {
    let prompt_path = cfg.prompt_md(day);
    if !prompt_path.is_file() {
        return Err(AppError::usage(format!(
            "no prompt.md for day {} — run `aoc new {}` first",
            day.n(),
            day.n()
        )));
    }
    let prompt_md = std::fs::read_to_string(&prompt_path)
        .map_err(|e| AppError::io(format!("cannot read {}", prompt_path.display()), e))?;

    let source = if review {
        let path = match cfg.lang {
            Lang::Hs => cfg
                .hs_dir()
                .join("src")
                .join(format!("Day{}", day.dd()))
                .join("Solution.hs"),
            Lang::Py => cfg.py_dir().join(format!("day{}.py", day.dd())),
        };
        Some(std::fs::read_to_string(&path).map_err(|e| {
            AppError::io(
                format!(
                    "cannot read {} — run `aoc new {}` first",
                    path.display(),
                    day.n()
                ),
                e,
            )
        })?)
    } else {
        None
    };

    match mentor::ask(cfg, &prompt_md, source.as_deref())? {
        Some(body) => {
            let now = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
            let markdown = mentor::with_header(cfg.year, day, cfg.lang, &cfg.llm.model, &now, &body);
            let path = cfg.mentor_md(day);
            std::fs::write(&path, markdown)
                .map_err(|e| AppError::io(format!("cannot write {}", path.display()), e))?;
            println!("mentor: {}", path.display());
        }
        None => println!("mentor skipped — no AOC_LLM_API_KEY"),
    }
    Ok(())
}
