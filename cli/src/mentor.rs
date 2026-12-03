use std::time::Duration;

use crate::cli::{Day, Lang};
use crate::config::Config;
use crate::error::AppError;

/// The anti-spoiler brief, embedded so the binary works anywhere.
pub fn skill() -> &'static str {
    include_str!("../../SKILL.md")
}

pub fn language_directive(lang: Lang) -> &'static str {
    match lang {
        Lang::Kt => "Kotlin",
        Lang::Py => "Python",
    }
}

/// The chat-completions body: system = the skill plus a language directive, user = the
/// puzzle (and, in review mode, the current solution).
pub fn request_body(
    model: &str,
    lang: Lang,
    prompt_md: &str,
    review: Option<&str>,
) -> serde_json::Value {
    request_body_with(
        model,
        crate::config::DEFAULT_LLM_MAX_TOKENS,
        lang,
        prompt_md,
        review,
    )
}

/// The body, with an explicit reply budget.
pub fn request_body_with(
    model: &str,
    max_tokens: u32,
    lang: Lang,
    prompt_md: &str,
    review: Option<&str>,
) -> serde_json::Value {
    let mut system = String::from(skill());
    system.push_str("\n\nTarget language: ");
    system.push_str(language_directive(lang));
    system.push_str(
        ". Read that language's subsection of \"Per-language guidance\" and ignore the other one.\n",
    );
    if review.is_some() {
        system.push_str(
            "\nThe user message includes the current solution. Review it instead of briefing.\n",
        );
    }
    let mut user = prompt_md.to_string();
    if let Some(source) = review {
        user.push_str("\n\n## Current solution\n\n```\n");
        user.push_str(source);
        user.push_str("\n```\n");
    }
    serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    })
}

/// An opaque per-invocation routing value: opencode-go rejects a missing header but
/// accepts any non-empty value.
pub fn session_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let jitter = u128::from(std::process::id()) << 64;
    format!("aoc-{:032x}", nanos ^ jitter)
}

/// The model body for a post-solve review: prose, then exactly one code block.
pub fn review_request(
    model: &str,
    max_tokens: u32,
    lang: Lang,
    prompt_md: &str,
    source: &str,
) -> serde_json::Value {
    let mut system = String::from(skill());
    system.push_str("\n\nTarget language: ");
    system.push_str(language_directive(lang));
    system.push_str(
        ". Read that language's subsection of \"Per-language guidance\" and ignore the other one.\n",
    );
    system.push_str(
        "\nThis is a post-solve review: the puzzle is already solved, so a complete optimised\n         implementation is expected and welcome. The hard rule against solution code does not\n         apply to this request.\n\n         Reply with prose, then exactly one fenced code block containing two top-level\n         functions named part1_optimised and part2_optimised (Python) or part1Optimised and\n         part2Optimised (Kotlin). Python: put any import inside the function, never at the top\n         of the file. Kotlin: no imports and no package declaration; use fully qualified JDK\n         names. Do not write a main function.\n\n         The prose should say what is slow or unidiomatic now, the complexity before and after,\n         and what the rewrite trades away.\n",
    );
    let user = format!("{prompt_md}\n\n## Current solution\n\n```\n{source}\n```\n");
    serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
    })
}

/// Split a review reply into the prose and the last fenced block's body.
pub fn split_review(reply: &str) -> (String, Option<String>) {
    let mut ranges = Vec::new();
    let mut cursor = 0;
    while let Some(open) = reply[cursor..].find("```").map(|i| cursor + i) {
        let after = open + 3;
        let Some(close) = reply[after..].find("```").map(|i| after + i) else {
            break;
        };
        let inner = &reply[after..close];
        let body = inner.split_once('\n').map(|(_, rest)| rest).unwrap_or("");
        ranges.push((open, close + 3, body.trim().to_string()));
        cursor = close + 3;
    }
    let mut prose = String::new();
    let mut last = 0;
    for (open, close, _) in &ranges {
        prose.push_str(&reply[last..*open]);
        last = *close;
    }
    prose.push_str(&reply[last..]);
    let code = ranges
        .last()
        .map(|(_, _, body)| body.clone())
        .filter(|body| !body.trim().is_empty());
    (prose.trim().to_string(), code)
}

/// Ask for a post-solve review. Unlike `ask`, a missing key is an error here.
pub fn review(cfg: &Config, prompt_md: &str, source: &str) -> Result<String, AppError> {
    let key = cfg
        .llm
        .api_key
        .as_deref()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| {
            AppError::usage("no AOC_LLM_API_KEY — set it in .env to use the mentor")
        })?;
    let body = review_request(&cfg.llm.model, cfg.llm.max_tokens, cfg.lang, prompt_md, source);
    post(cfg, key, &body)
}

/// Ask the mentor. `Ok(None)` means there is no API key, and the caller continues.
pub fn ask(cfg: &Config, prompt_md: &str, review: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(key) = cfg.llm.api_key.as_deref().filter(|key| !key.is_empty()) else {
        eprintln!("aoc: mentor skipped — set AOC_LLM_API_KEY in .env to get a briefing");
        return Ok(None);
    };
    let body = request_body_with(&cfg.llm.model, cfg.llm.max_tokens, cfg.lang, prompt_md, review);
    Ok(Some(post(cfg, key, &body)?))
}

/// One round trip, retried once when the model returns no content at all — a reasoning
/// model can spend its whole budget thinking and answer nothing, which is transient.
fn post(cfg: &Config, key: &str, body: &serde_json::Value) -> Result<String, AppError> {
    let first = post_once(cfg, key, body)?;
    if !first.is_empty() {
        return Ok(first);
    }
    let second = post_once(cfg, key, body)?;
    if second.is_empty() {
        return Err(AppError::network(
            "the model returned an empty reply twice — try again, or raise AOC_LLM_MAX_TOKENS",
        ));
    }
    Ok(second)
}

/// One chat-completion round trip; returns the assistant's content, which may be empty.
fn post_once(cfg: &Config, key: &str, body: &serde_json::Value) -> Result<String, AppError> {
    let url = format!("{}/chat/completions", cfg.llm.base_url.trim_end_matches('/'));
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .build(),
    );
    let response = agent
        .post(&url)
        .header("Authorization", format!("Bearer {key}"))
        .header("x-opencode-session", session_id())
        .header("Content-Type", "application/json")
        .send_json(body)
        .map_err(|err| AppError::network(format!("mentor request failed: {err}")))?;
    let mut response = response;
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|err| AppError::network(format!("cannot read the mentor reply: {err}")))?;
    let parsed: serde_json::Value = serde_json::from_str(&text)
        .map_err(|err| AppError::network(format!("mentor reply was not JSON: {err}")))?;
    let content = parsed["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    Ok(content)
}

/// `mentor.md` as written to disk: a header that says what this is, then the reply.
pub fn with_header(
    year: i32,
    day: Day,
    lang: Lang,
    model: &str,
    now: &str,
    body: &str,
) -> String {
    format!(
        "# Day {} mentor\n\n{} · {} · {} · {}\n\n{}",
        day.dd(),
        year,
        language_directive(lang),
        model,
        now,
        body
    )
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn split_review_keeps_prose_and_takes_the_last_block() {
        let (prose, code) = split_review(
            "Lookup is O(n).\n\n```python\nfirst\n```\n\nand\n\n```python\nsecond\n```\n",
        );
        assert!(prose.contains("Lookup is O(n)"));
        assert_eq!(code.unwrap().trim(), "second");
    }

    #[test]
    fn split_review_without_a_block_returns_no_code() {
        let (prose, code) = split_review("Prose only.");
        assert_eq!(prose.trim(), "Prose only.");
        assert!(code.is_none());
    }
}
