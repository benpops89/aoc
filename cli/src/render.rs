use std::path::{Path, PathBuf};

use crate::cli::Day;
use crate::error::AppError;

/// Values interpolated into templates and template paths.
pub struct Ctx {
    pub year: i32,
    pub day: Day,
    /// The Part 1 answer AoC states for the sample, when it states one.
    pub answer: Option<String>,
    /// Part Two's answer, once AoC has unlocked it and states one.
    pub answer2: Option<String>,
}

impl Ctx {
    pub fn new(year: i32, day: Day) -> Self {
        Ctx { year, day, answer: None, answer2: None }
    }

    pub fn with_answers(
        year: i32,
        day: Day,
        answer: Option<impl Into<String>>,
        answer2: Option<impl Into<String>>,
    ) -> Self {
        Ctx {
            year,
            day,
            answer: answer.map(Into::into),
            answer2: answer2.map(Into::into),
        }
    }

    /// What the test compares against: a bare number, a quoted string, or `"TODO"`.
    fn answer_literal(&self) -> String {
        literal(self.answer.as_deref())
    }

    fn answer2_literal(&self) -> String {
        literal(self.answer2.as_deref())
    }

    /// The Part Two test, emitted only when its answer is known.
    fn part_two_test(&self, kotlin: bool) -> String {
        let Some(answer) = self.answer2.as_deref().map(str::trim).filter(|a| !a.is_empty()) else {
            return String::new();
        };
        if kotlin {
            format!(
                "    @Test\n    fun part2OnTheSample() {{\n        val sample2 = Utils.sample2({year}, {n})\n        if (sample2.isBlank()) return\n        assertEquals({answer}, part2(sample2))\n    }}\n",
                year = self.year,
                n = self.day.n(),
                answer = quote_if_word(answer),
            )
        } else {
            format!(
                "@pytest.fixture\ndef sample2() -> str:\n    text = sample2_text({year}, {n})\n    if not text.strip():\n        pytest.skip(\"no extended sample for this day\")\n    return text\n\n\ndef test_part2_sample(sample2: str) -> None:\n    assert part2(sample2) == {answer}\n\n",
                year = self.year,
                n = self.day.n(),
                answer = quote_if_word(answer),
            )
        }
    }
}

/// What `scaffold` wrote and what it left alone.
#[derive(Debug, Default)]
pub struct Scaffold {
    pub created: Vec<PathBuf>,
    pub replaced: Vec<PathBuf>,
    pub skipped: Vec<PathBuf>,
}

/// Every file `aoc new` creates, as (template body, target path template).
const TEMPLATES: [(&str, &str); 4] = [
    (
        include_str!("../templates/Day.kt.tpl"),
        "kotlin/src/main/kotlin/Day{{DD}}.kt",
    ),
    (
        include_str!("../templates/DayTest.kt.tpl"),
        "kotlin/src/test/kotlin/Day{{DD}}Test.kt",
    ),
    (
        include_str!("../templates/day.py.tpl"),
        "python/day{{DD}}.py",
    ),
    (
        include_str!("../templates/test_day.py.tpl"),
        "python/test_day{{DD}}.py",
    ),
];

/// Replace exactly `{{YEAR}}`, `{{DAY}}` and `{{DD}}`, left to right, once each.
pub fn substitute(template: &str, ctx: &Ctx) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let replacement = if let Some(after) = tail.strip_prefix("{{YEAR}}") {
            (ctx.year.to_string(), after)
        } else if let Some(after) = tail.strip_prefix("{{DAY}}") {
            (ctx.day.n().to_string(), after)
        } else if let Some(after) = tail.strip_prefix("{{DD}}") {
            (ctx.day.dd(), after)
        } else if let Some(after) = tail.strip_prefix("{{ANSWER}}") {
            (ctx.answer_literal(), after)
        } else if let Some(after) = tail.strip_prefix("{{ANSWER2}}") {
            (ctx.answer2_literal(), after)
        } else if let Some(after) = tail.strip_prefix("{{PART_TWO_TEST}}") {
            (ctx.part_two_test(false), after)
        } else if let Some(after) = tail.strip_prefix("{{PART_TWO_TEST_KT}}") {
            (ctx.part_two_test(true), after)
        } else {
            out.push_str("{{");
            rest = &tail[2..];
            continue;
        };
        out.push_str(&replacement.0);
        rest = replacement.1;
    }
    out.push_str(rest);
    out
}

/// The two test files, written twice: once with `TODO`, once with the real answer.
const TEST_TEMPLATES: [(&str, &str); 2] = [
    (
        include_str!("../templates/DayTest.kt.tpl"),
        "kotlin/src/test/kotlin/Day{{DD}}Test.kt",
    ),
    (
        include_str!("../templates/test_day.py.tpl"),
        "python/test_day{{DD}}.py",
    ),
];

/// Seed the sample assertion with the answer AoC states — but only into a test file that is
/// still exactly what `scaffold` wrote. Anything the author has touched is left alone.
pub fn apply_answer(root: &Path, ctx: &Ctx) -> Result<Vec<PathBuf>, AppError> {
    if ctx.answer.is_none() {
        return Ok(Vec::new());
    }
    // A file is fair game while it still matches something this CLI itself wrote: plain
    // `TODO`, Part One seeded, or both seeded. Anything else is the author's.
    let ours = |body: &str| -> Vec<String> {
        let candidates = [
            Ctx::new(ctx.year, ctx.day),
            Ctx::with_answers(ctx.year, ctx.day, ctx.answer.clone(), None::<String>),
            Ctx::with_answers(ctx.year, ctx.day, ctx.answer.clone(), ctx.answer2.clone()),
        ];
        candidates.iter().map(|candidate| substitute(body, candidate)).collect()
    };
    let mut written = Vec::new();
    for (body, relative) in TEST_TEMPLATES {
        let target = root.join(substitute(relative, ctx));
        let Ok(current) = std::fs::read_to_string(&target) else {
            continue;
        };
        if !ours(body).iter().any(|rendered| *rendered == current) {
            continue;
        }
        std::fs::write(&target, substitute(body, ctx))
            .map_err(|e| AppError::io(format!("cannot write {}", target.display()), e))?;
        written.push(target);
    }
    Ok(written)
}

/// Write every missing day file under `root`. Existing files are kept unless `force`,
/// in which case the templates are written over them and recorded in `replaced`.
pub fn scaffold(root: &Path, ctx: &Ctx, force: bool) -> Result<Scaffold, AppError> {
    let mut scaffold = Scaffold::default();
    for (body, relative) in TEMPLATES {
        let target = root.join(substitute(relative, ctx));
        let existed = target.exists();
        if existed && !force {
            scaffold.skipped.push(target);
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::io(format!("cannot create {}", parent.display()), e)
            })?;
        }
        std::fs::write(&target, substitute(body, ctx))
            .map_err(|e| AppError::io(format!("cannot write {}", target.display()), e))?;
        if existed {
            scaffold.replaced.push(target);
        } else {
            scaffold.created.push(target);
        }
    }
    Ok(scaffold)
}

fn literal(answer: Option<&str>) -> String {
    let Some(answer) = answer.map(str::trim).filter(|a| !a.is_empty()) else {
        return "\"TODO\"".to_string();
    };
    quote_if_word(answer)
}

fn quote_if_word(answer: &str) -> String {
    let digits = answer.strip_prefix('-').unwrap_or(answer);
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        answer.to_string()
    } else {
        format!("\"{}\"", answer.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_three_placeholders() {
        assert_eq!(
            substitute("{{YEAR}}/{{DD}}/{{DAY}}", &Ctx::new(2026, Day::new(3))),
            "2026/03/3"
        );
    }

    #[test]
    fn leaves_unknown_placeholders_alone() {
        assert_eq!(substitute("{{NOPE}}", &Ctx::new(2026, Day::new(1))), "{{NOPE}}");
    }
}
