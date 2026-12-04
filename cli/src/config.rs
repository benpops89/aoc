use std::path::{Path, PathBuf};

use chrono::Datelike;

use crate::cli::{Day, Lang};
use crate::error::AppError;

pub const DEFAULT_LLM_BASE_URL: &str = "https://opencode.ai/inference/go/openai/v1";
pub const DEFAULT_LLM_MODEL: &str = "deepseek-v4.1-flash";
pub const DEFAULT_LLM_MAX_TOKENS: u32 = 4000;
pub const DEFAULT_AOC_BASE_URL: &str = "https://adventofcode.com";
pub const DEFAULT_USER_AGENT: &str = "aoc-cli (github.com/ben/aoc)";

/// `KEY=VALUE` lines from a `.env` file, in order. Quotes are stripped, blanks and
/// `#` comments skipped, and a leading `export ` ignored.
pub fn parse_dotenv(text: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value);
        entries.push((key.to_string(), value.to_string()));
    }
    entries
}

/// `--lang` wins, then `AOC_LANG`, then Python — the language a day gets tried in first.
pub fn resolve_lang(flag: Option<Lang>, get: &dyn Fn(&str) -> Option<String>) -> Lang {
    flag.or_else(|| get("AOC_LANG").and_then(|v| v.parse().ok()))
        .unwrap_or(Lang::Py)
}

/// The nearest ancestor of `start` that holds a `mise.toml`.
pub fn find_root(start: &Path) -> Result<PathBuf, AppError> {
    let start = if start.is_absolute() {
        start.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| AppError::io("cannot read the working directory", e))?
            .join(start)
    };
    start
        .ancestors()
        .find(|dir| dir.join("mise.toml").is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            AppError::usage(format!(
                "no mise.toml found in {} or any parent — run `aoc` from inside the repo",
                start.display()
            ))
        })
}

#[derive(Debug, Clone)]
pub struct Llm {
    pub api_key: Option<String>,
    pub base_url: String,
    pub model: String,
    /// Reply budget; a reasoning model needs headroom or it answers nothing.
    pub max_tokens: u32,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub root: PathBuf,
    pub year: i32,
    pub lang: Lang,
    pub offline: bool,
    pub session: Option<String>,
    pub user_agent: String,
    pub aoc_base: String,
    pub llm: Llm,
}

impl Config {
    pub fn resolve(
        global: &crate::cli::Global,
        cwd: &Path,
        get: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Config, AppError> {
        let root = find_root(cwd)?;
        let dotenv = std::fs::read_to_string(root.join(".env"))
            .map(|text| parse_dotenv(&text))
            .unwrap_or_default();
        let lookup = |key: &str| {
            get(key)
                .or_else(|| {
                    dotenv
                        .iter()
                        .find(|(k, _)| k == key)
                        .map(|(_, v)| v.clone())
                })
                .filter(|v| !v.is_empty())
        };
        Ok(Config {
            year: global
                .year
                .unwrap_or_else(|| chrono::Local::now().year()),
            lang: resolve_lang(global.lang, &lookup),
            offline: global.offline,
            session: lookup("AOC_SESSION"),
            user_agent: lookup("AOC_USER_AGENT").unwrap_or_else(|| DEFAULT_USER_AGENT.to_string()),
            aoc_base: lookup("AOC_BASE_URL").unwrap_or_else(|| DEFAULT_AOC_BASE_URL.to_string()),
            llm: Llm {
                api_key: lookup("AOC_LLM_API_KEY"),
                base_url: lookup("AOC_LLM_BASE_URL")
                    .unwrap_or_else(|| DEFAULT_LLM_BASE_URL.to_string()),
                model: lookup("AOC_LLM_MODEL").unwrap_or_else(|| DEFAULT_LLM_MODEL.to_string()),
                max_tokens: lookup("AOC_LLM_MAX_TOKENS")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(DEFAULT_LLM_MAX_TOKENS),
            },
            root,
        })
    }

    pub fn input_dir(&self, day: Day) -> PathBuf {
        self.root.join("inputs").join(self.year.to_string()).join(format!("day{}", day.dd()))
    }

    pub fn input_txt(&self, day: Day) -> PathBuf {
        self.input_dir(day).join("input.txt")
    }

    pub fn sample_txt(&self, day: Day) -> PathBuf {
        self.input_dir(day).join("sample.txt")
    }

    pub fn prompt_md(&self, day: Day) -> PathBuf {
        self.input_dir(day).join("prompt.md")
    }

    /// The mentor brief for the active language, beside that language's code: the brief
    /// names modules and idioms, so Python's and Kotlin's are different documents.
    pub fn mentor_md(&self, day: Day) -> PathBuf {
        match self.lang {
            Lang::Kt => self
                .kt_dir()
                .join("src/main/kotlin")
                .join(format!("Day{}Mentor.md", day.dd())),
            Lang::Py => self.py_dir().join(format!("day{}_mentor.md", day.dd())),
        }
    }

    /// The review prose for the active language, beside the review's code file.
    pub fn review_md(&self, day: Day) -> PathBuf {
        match self.lang {
            Lang::Kt => self
                .kt_dir()
                .join("src/main/kotlin")
                .join(format!("Day{}Review.md", day.dd())),
            Lang::Py => self.py_dir().join(format!("day{}_review.md", day.dd())),
        }
    }

    pub fn kt_dir(&self) -> PathBuf {
        self.root.join("kotlin")
    }

    pub fn py_dir(&self) -> PathBuf {
        self.root.join("python")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_precedence_is_flag_then_env_then_default() {
        let env = |k: &str| (k == "AOC_LANG").then(|| "py".to_string());
        assert_eq!(resolve_lang(Some(Lang::Kt), &env), Lang::Kt);
        assert_eq!(resolve_lang(None, &env), Lang::Py);
        assert_eq!(resolve_lang(None, &|_: &str| None), Lang::Py);
        assert_eq!(resolve_lang(None, &|_: &str| Some("kt".into())), Lang::Kt);
        assert_eq!(resolve_lang(None, &|_: &str| Some("garbage".into())), Lang::Py);
    }

    #[test]
    fn dotenv_parsing_covers_quotes_comments_and_blanks() {
        let parsed = parse_dotenv("# c\n\nA=1\nexport B=\"two words\"\nC='three'\nD=\n");
        assert_eq!(
            parsed,
            vec![
                ("A".to_string(), "1".to_string()),
                ("B".to_string(), "two words".to_string()),
                ("C".to_string(), "three".to_string()),
                ("D".to_string(), "".to_string()),
            ]
        );
    }
}
