use std::path::{Path, PathBuf};

use crate::cli::Day;
use crate::error::AppError;

/// Values interpolated into templates and template paths.
pub struct Ctx {
    pub year: i32,
    pub day: Day,
}

/// What `scaffold` wrote and what it left alone.
#[derive(Debug, Default)]
pub struct Scaffold {
    pub created: Vec<PathBuf>,
    pub skipped: Vec<PathBuf>,
}

/// Every file `aoc new` creates, as (template body, target path template).
const TEMPLATES: [(&str, &str); 5] = [
    (
        include_str!("../templates/Solution.hs.tpl"),
        "haskell/src/Day{{DD}}/Solution.hs",
    ),
    (
        include_str!("../templates/DaySpec.hs.tpl"),
        "haskell/test/Day{{DD}}Spec.hs",
    ),
    (
        include_str!("../templates/Day.hs.tpl"),
        "haskell/app/Day{{DD}}.hs",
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

/// Write every missing day file under `root`. Existing files are never touched.
pub fn scaffold(root: &Path, ctx: &Ctx) -> Result<Scaffold, AppError> {
    let mut scaffold = Scaffold::default();
    for (body, relative) in TEMPLATES {
        let target = root.join(substitute(relative, ctx));
        if target.exists() {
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
        scaffold.created.push(target);
    }
    Ok(scaffold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_three_placeholders() {
        assert_eq!(
            substitute("{{YEAR}}/{{DD}}/{{DAY}}", &Ctx { year: 2026, day: Day::new(3) }),
            "2026/03/3"
        );
    }

    #[test]
    fn leaves_unknown_placeholders_alone() {
        assert_eq!(substitute("{{NOPE}}", &Ctx { year: 2026, day: Day::new(1) }), "{{NOPE}}");
    }
}
