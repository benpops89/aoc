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
        Lang::Hs => "Haskell",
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
        "max_tokens": 4000,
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

/// Ask the mentor. `Ok(None)` means there is no API key, and the caller continues.
pub fn ask(cfg: &Config, prompt_md: &str, review: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(key) = cfg.llm.api_key.as_deref().filter(|key| !key.is_empty()) else {
        eprintln!("aoc: mentor skipped — set AOC_LLM_API_KEY in .env to get a briefing");
        return Ok(None);
    };
    let url = format!("{}/chat/completions", cfg.llm.base_url.trim_end_matches('/'));
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .build(),
    );
    let body = request_body(&cfg.llm.model, cfg.lang, prompt_md, review);
    let response = agent
        .post(&url)
        .header("Authorization", format!("Bearer {key}"))
        .header("x-opencode-session", session_id())
        .header("Content-Type", "application/json")
        .send_json(&body)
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
    if content.is_empty() {
        return Err(AppError::network("mentor returned an empty reply"));
    }
    Ok(Some(content))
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
