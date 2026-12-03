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
