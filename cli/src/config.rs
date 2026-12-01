use crate::cli::Lang;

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

/// `--lang` wins, then `AOC_LANG`, then Haskell. Unparsable values fall through.
pub fn resolve_lang(flag: Option<Lang>, get: &dyn Fn(&str) -> Option<String>) -> Lang {
    flag.or_else(|| get("AOC_LANG").and_then(|v| v.parse().ok()))
        .unwrap_or(Lang::Hs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_precedence_is_flag_then_env_then_default() {
        let env = |k: &str| (k == "AOC_LANG").then(|| "py".to_string());
        assert_eq!(resolve_lang(Some(Lang::Hs), &env), Lang::Hs);
        assert_eq!(resolve_lang(None, &env), Lang::Py);
        assert_eq!(resolve_lang(None, &|_: &str| None), Lang::Hs);
        assert_eq!(resolve_lang(None, &|_: &str| Some("garbage".into())), Lang::Hs);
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
