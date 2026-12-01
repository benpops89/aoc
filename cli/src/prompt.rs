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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictKind {
    Correct,
    AlreadySolved,
    Wrong,
    TooLow,
    TooHigh,
    TooSoon,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub kind: VerdictKind,
    /// AoC's own words about the answer, whitespace collapsed.
    pub message: String,
    /// The wait AoC names, e.g. `2s`, when it says the answer came too soon.
    pub wait: Option<String>,
    /// The Part Two article, when this response unlocked it.
    pub part_two: Option<String>,
}

/// Read AoC's answer page: what it decided, what it said, and any Part Two it unlocked.
pub fn parse_verdict(html: &str) -> Verdict {
    let document = Html::parse_document(html);
    let main_text = document
        .select(&Selector::parse("main").expect("valid selector"))
        .map(|main| collapse(&main.text().collect::<String>()))
        .collect::<Vec<_>>()
        .join(" ");
    let paragraphs = |selector: &str| {
        document
            .select(&Selector::parse(selector).expect("valid selector"))
            .map(|paragraph| collapse(&paragraph.text().collect::<String>()))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };
    // AoC's verdict paragraphs are direct children of <main>; fall back to any paragraph,
    // then to the whole page text, so a markup change cannot silently break submission.
    let mut message = paragraphs("main > p");
    if message.is_empty() {
        message = paragraphs("main p");
    }
    if message.is_empty() {
        message = main_text.clone();
    }
    let lower = format!("{main_text} {message}").to_lowercase();
    let kind = if lower.contains("too recently") {
        VerdictKind::TooSoon
    } else if lower.contains("already solved") {
        VerdictKind::AlreadySolved
    } else if lower.contains("too low") {
        VerdictKind::TooLow
    } else if lower.contains("too high") {
        VerdictKind::TooHigh
    } else if lower.contains("not the right answer") {
        VerdictKind::Wrong
    } else if lower.contains("right answer") {
        VerdictKind::Correct
    } else {
        VerdictKind::Unknown
    };
    Verdict {
        wait: (kind == VerdictKind::TooSoon).then(|| wait_text(&message)).flatten(),
        part_two: to_markdown_parts(html).first().cloned(),
        message,
        kind,
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `you have 2s left to wait` -> `2s`.
fn wait_text(message: &str) -> Option<String> {
    let start = message.find("you have ")? + "you have ".len();
    let rest = &message[start..];
    let end = rest.find(' ')?;
    Some(rest[..end].to_string())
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
    fn no_code_block_means_no_sample() {
        assert!(first_code_block(include_str!("../tests/fixtures/day05_nocode.html")).is_none());
    }

    #[test]
    fn classifies_each_aoc_verdict() {
        let cases = [
            ("answer_correct.html", VerdictKind::Correct),
            ("answer_wrong.html", VerdictKind::Wrong),
            ("answer_too_low.html", VerdictKind::TooLow),
            ("answer_too_soon.html", VerdictKind::TooSoon),
            ("answer_already_solved.html", VerdictKind::AlreadySolved),
        ];
        for (file, kind) in cases {
            let html = match file {
                "answer_correct.html" => include_str!("../tests/fixtures/answer_correct.html"),
                "answer_wrong.html" => include_str!("../tests/fixtures/answer_wrong.html"),
                "answer_too_low.html" => include_str!("../tests/fixtures/answer_too_low.html"),
                "answer_too_soon.html" => include_str!("../tests/fixtures/answer_too_soon.html"),
                _ => include_str!("../tests/fixtures/answer_already_solved.html"),
            };
            let verdict = parse_verdict(html);
            assert_eq!(verdict.kind, kind, "{file}");
            assert!(!verdict.message.is_empty(), "{file}");
        }
    }

    #[test]
    fn correct_part_one_also_yields_part_two() {
        let verdict = parse_verdict(include_str!("../tests/fixtures/answer_correct.html"));
        assert!(verdict.part_two.unwrap().contains("Part Two"));
    }

    #[test]
    fn correct_day25_has_no_part_two() {
        let verdict = parse_verdict(include_str!("../tests/fixtures/answer_correct_day25.html"));
        assert_eq!(verdict.kind, VerdictKind::Correct);
        assert!(verdict.part_two.is_none());
    }

    #[test]
    fn too_soon_carries_the_wait_text() {
        let verdict = parse_verdict(include_str!("../tests/fixtures/answer_too_soon.html"));
        assert_eq!(verdict.wait.as_deref(), Some("2s"));
    }

    #[test]
    fn unrecognised_bodies_are_unknown_but_keep_their_text() {
        let verdict = parse_verdict("<main><p>Something new happened.</p></main>");
        assert_eq!(verdict.kind, VerdictKind::Unknown);
        assert!(verdict.message.contains("Something new happened"));
    }
}

#[cfg(test)]
mod verdict_nesting_tests {
    use super::*;

    #[test]
    fn verdict_nested_in_an_article_is_still_classified() {
        let html = r#"<main><article class="day-desc"><p>That's not the right answer.</p></article></main>"#;
        let verdict = parse_verdict(html);
        assert_eq!(verdict.kind, VerdictKind::Wrong);
        assert!(verdict.message.contains("not the right answer"));
    }
}
