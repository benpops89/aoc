use crate::cli::{Day, Lang};
use crate::config::Config;
use crate::error::AppError;
use crate::mentor;

/// Post-solve: print the model's prose and write its optimised code next to the day, in a
/// file the harness never builds or collects.
pub fn run(cfg: &Config, day: Day) -> Result<(), AppError> {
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

    let source_path = source_path(cfg, day);
    let source = std::fs::read_to_string(&source_path).map_err(|e| {
        AppError::io(
            format!(
                "cannot read {} — run `aoc new {}` first",
                source_path.display(),
                day.n()
            ),
            e,
        )
    })?;

    let reply = mentor::review(cfg, &prompt_md, &source)?;
    let (prose, code) = mentor::split_review(&reply);
    if !prose.is_empty() {
        println!("{prose}");
        let notes = cfg.input_dir(day).join("review.md");
        std::fs::write(&notes, note_body(cfg, day, &prose))
            .map_err(|e| AppError::io(format!("cannot write {}", notes.display()), e))?;
        println!("notes: {}", notes.display());
    }
    let Some(code) = code else {
        return Err(AppError::network(
            "the review reply had no fenced code block — nothing written",
        ));
    };

    let target = review_path(cfg, day);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| AppError::io(format!("cannot create {}", parent.display()), e))?;
    }
    std::fs::write(&target, render(cfg, day, &code))
        .map_err(|e| AppError::io(format!("cannot write {}", target.display()), e))?;
    if cfg.lang == Lang::Kt {
        let days = crate::gradle::discover(&cfg.kt_dir())?;
        crate::gradle::write(&cfg.kt_dir(), &days)?;
    }
    println!("review: {}", target.display());
    Ok(())
}

fn source_path(cfg: &Config, day: Day) -> std::path::PathBuf {
    match cfg.lang {
        Lang::Kt => cfg
            .kt_dir()
            .join("src/main/kotlin")
            .join(format!("Day{}.kt", day.dd())),
        Lang::Py => cfg.py_dir().join(format!("day{}.py", day.dd())),
    }
}

fn review_path(cfg: &Config, day: Day) -> std::path::PathBuf {
    match cfg.lang {
        Lang::Kt => cfg
            .kt_dir()
            .join("src/main/kotlin")
            .join(format!("Day{}Review.kt", day.dd())),
        Lang::Py => cfg.py_dir().join(format!("day{}_review.py", day.dd())),
    }
}

/// `review.md`: the prose, with the same header the code file gets.
fn note_body(cfg: &Config, day: Day, prose: &str) -> String {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M");
    format!(
        "# Day {dd} review\n\n{year} · {lang} · {model} · {now}\n\n{prose}\n",
        dd = day.dd(),
        year = cfg.year,
        lang = match cfg.lang {
            Lang::Kt => "Kotlin",
            Lang::Py => "Python",
        },
        model = cfg.llm.model,
    )
}

/// Header, the model's code, and a `main` so the two files can be run and compared.
fn render(cfg: &Config, day: Day, code: &str) -> String {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M");
    match cfg.lang {
        Lang::Py => format!(
            "# aoc review · day {dd} · Python · {model} · {now}\n\n{code}\n\n\nif __name__ == \"__main__\":\n    from utils import input_text\n\n    raw = input_text({year}, {n})\n    print(\"part 1:\", part1_optimised(raw))\n    print(\"part 2:\", part2_optimised(raw))\n",
            dd = day.dd(),
            model = cfg.llm.model,
            year = cfg.year,
            n = day.n(),
        ),
        Lang::Kt => format!(
            "// aoc review · day {dd} · Kotlin · {model} · {now}\n\n{code}\n\nfun main() {{\n    val raw = Utils.input({year}, {n})\n    println(\"part 1: \" + part1Optimised(raw))\n    println(\"part 2: \" + part2Optimised(raw))\n}}\n",
            dd = day.dd(),
            model = cfg.llm.model,
            year = cfg.year,
            n = day.n(),
        ),
    }
}
