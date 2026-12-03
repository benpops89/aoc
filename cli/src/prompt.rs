use scraper::{Html, Selector};

/// Each `main article.day-desc` of the puzzle page, converted to Markdown in document
/// order. Part Two appears here as soon as AoC serves it.
pub fn to_markdown_parts(html: &str) -> Vec<String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("main article.day-desc").expect("valid selector");
    document
        .select(&selector)
        .map(|article| htmd::convert(&article.html()).unwrap_or_default())
        .map(|markdown| markdown.trim().to_string())
        .filter(|markdown| !markdown.is_empty())
        .collect()
}

/// The whole puzzle description as one Markdown document.
pub fn to_prompt_md(html: &str) -> String {
    to_markdown_parts(html).join("\n\n")
}

/// How many parts the Markdown holds: one until Part Two appears.
pub fn part_count(prompt_md: &str) -> usize {
    1 + prompt_md.matches("--- Part ").count()
}

/// The first code block of the puzzle page, verbatim — the sample input, as AoC shows it.
pub fn first_code_block(html: &str) -> Option<String> {
    let document = Html::parse_document(html);
    let with_code = Selector::parse("main article.day-desc pre code").expect("valid selector");
    let bare_pre = Selector::parse("main article.day-desc pre").expect("valid selector");
    let text = document
        .select(&with_code)
        .next()
        .or_else(|| document.select(&bare_pre).next())
        .map(|element| element.text().collect::<String>())?;
    if text.trim().is_empty() { None } else { Some(text) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_articles_become_markdown_in_order() {
        let md = to_prompt_md(include_str!("../tests/fixtures/day01.html"));
        assert!(md.contains("--- Day 1: Example ---"));
        assert!(md.contains("--- Part Two ---"));
        assert!(md.find("Day 1: Example").unwrap() < md.find("Part Two").unwrap());
        assert!(!md.contains("<article") && !md.contains("<nav"));
    }

    #[test]
    fn first_code_block_is_the_sample_verbatim() {
        let sample = first_code_block(include_str!("../tests/fixtures/day01.html")).unwrap();
        assert_eq!(sample, "1\n2\n");
    }

    #[test]
    fn part_count_reads_the_heading_tags() {
        assert_eq!(part_count("## --- Day 1: X ---\n\ntext"), 1);
        assert_eq!(
            part_count("## --- Day 1: X ---\n\ntext\n\n## --- Part Two ---\n\nmore"),
            2
        );
        assert_eq!(part_count(""), 1);
    }

    #[test]
    fn no_code_block_means_no_sample() {
        assert!(first_code_block(include_str!("../tests/fixtures/day05_nocode.html")).is_none());
    }
}

/// The Part 1 answer AoC states for the sample, e.g. "the answer would be `24000`".
/// Only the first article is read, and only a short, answer-shaped token is accepted —
/// a wrong guess in the generated test is worse than no guess.
pub fn sample_answer(prompt_md: &str) -> Option<String> {
    let part_one = prompt_md
        .split("--- Part ")
        .next()
        .unwrap_or(prompt_md)
        .to_string();
    for marker in ["answer would be", "the answer is", "answer is"] {
        let Some(at) = part_one.to_lowercase().find(marker) else {
            continue;
        };
        let rest = &part_one[at + marker.len()..];
        let line = rest.lines().next().unwrap_or(rest);
        if let Some(token) = inline_tokens(line).into_iter().find(|t| is_answer_shaped(t)) {
            return Some(token);
        }
    }
    // No sentence states it. AoC's worked example almost always ends on the value, so take
    // the last bare number outside the sample block. A wrong seed shows up as a red test.
    last_number(&part_one)
}

fn last_number(part_one: &str) -> Option<String> {
    let mut in_fence = false;
    let mut last = None;
    for line in part_one.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        for token in inline_tokens(line) {
            if is_answer_shaped(&token) && token.chars().all(|c| c.is_ascii_digit()) {
                last = Some(token);
            }
        }
    }
    last
}

/// Inline spans in the order they appear: `code`, *em* and **strong** all count, because
/// htmd renders AoC's `<code>`/`<em>` as backticks, `_x_` and `**x**`.
fn inline_tokens(line: &str) -> Vec<String> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for delimiter in ['`', '_', '*'] {
        let mut rest = line;
        let mut offset = 0;
        while let Some(start) = rest.find(delimiter) {
            let after_start = start + delimiter.len_utf8();
            let Some(end) = rest[after_start..].find(delimiter) else {
                break;
            };
            let token = rest[after_start..after_start + end].trim();
            if !token.is_empty() {
                found.push((offset + start, token.to_string()));
            }
            let consumed = after_start + end + delimiter.len_utf8();
            offset += consumed;
            rest = &rest[consumed..];
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, token)| token).collect()
}

fn is_answer_shaped(token: &str) -> bool {
    if token.is_empty() || token.len() > 32 || token.contains(char::is_whitespace) {
        return false;
    }
    let digits = token.strip_prefix('-').unwrap_or(token);
    !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
        || token.chars().all(|c| c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod answer_tests {
    use super::*;

    #[test]
    fn sample_answer_reads_the_stated_part_one_answer() {
        let md = to_prompt_md(include_str!("../tests/fixtures/day07_answer.html"));
        assert_eq!(sample_answer(&md).as_deref(), Some("24000"));
    }

    #[test]
    fn sample_answer_reads_an_italic_word() {
        let md = to_prompt_md(include_str!("../tests/fixtures/day08_word_answer.html"));
        assert_eq!(sample_answer(&md).as_deref(), Some("mzfs"));
    }

    #[test]
    fn sample_answer_falls_back_to_the_last_number_when_no_sentence_states_it() {
        let md = to_prompt_md(include_str!("../tests/fixtures/day09_arithmetic.html"));
        assert_eq!(sample_answer(&md).as_deref(), Some("11"));
    }

    #[test]
    fn sample_answer_is_none_when_part_one_states_no_answer() {
        let md = to_prompt_md(include_str!("../tests/fixtures/day01.html"));
        assert!(sample_answer(&md).is_none());
    }
}
