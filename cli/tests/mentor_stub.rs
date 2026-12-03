mod support;

use aoc::cli::{Day, Lang};
use aoc::mentor;

#[test]
fn request_carries_model_skill_and_language_directive() {
    let body = mentor::request_body("deepseek-v4.1-flash", Lang::Kt, "PUZZLE TEXT", None);
    assert_eq!(body["model"], "deepseek-v4.1-flash");
    assert_eq!(body["max_tokens"], 4000);
    let messages = body["messages"].as_array().unwrap();
    let system = messages[0]["content"].as_str().unwrap();
    assert!(system.contains("Advent of Code"));
    assert!(system.contains("Kotlin"));
    assert!(messages[1]["content"].as_str().unwrap().contains("PUZZLE TEXT"));
}

#[test]
fn review_mode_includes_the_solution_source() {
    let body = mentor::request_body("m", Lang::Py, "P", Some("def part1(d): ..."));
    assert!(body["messages"][1]["content"].as_str().unwrap().contains("def part1"));
}

#[test]
fn ask_sends_session_header_and_returns_the_body() {
    let (base, rx) = support::stub_llm(include_str!("fixtures/mentor_response.json"));
    let cfg = support::cfg_with_llm(&base, Some("key".into()));
    let md = mentor::ask(&cfg, "P", None).unwrap().unwrap();
    assert!(md.contains("Grid constraints"));
    let lowered = rx.recv().unwrap().to_lowercase();
    assert!(lowered.contains("post /chat/completions"));
    assert!(lowered.contains("x-opencode-session: aoc-"));
    assert!(lowered.contains("authorization: bearer key"));
}

#[test]
fn missing_key_skips_without_failing() {
    let cfg = support::cfg_with_llm("http://127.0.0.1:1", None);
    assert!(mentor::ask(&cfg, "P", None).unwrap().is_none());
}

#[test]
fn header_names_day_language_and_model() {
    let out = mentor::with_header(2026, Day::new(2), Lang::Py, "glm-5.3-flash", "2026-12-02 20:11", "BODY");
    assert!(out.starts_with("# Day 02 mentor"));
    assert!(out.contains("Python") && out.contains("glm-5.3-flash") && out.ends_with("BODY"));
}

#[test]
fn system_prompt_points_at_the_per_language_section() {
    let body = mentor::request_body("m", Lang::Py, "P", None);
    let system = body["messages"][0]["content"].as_str().unwrap();
    assert!(system.contains("Per-language guidance"));
    assert!(system.contains("Target language: Python"));
    assert!(system.contains("### Python") && system.contains("### Kotlin"));
}

#[test]
fn an_empty_reply_is_retried_once() {
    let empty = r##"{"choices":[{"finish_reason":"length","message":{"role":"assistant","content":""}}]}"##;
    let good = r##"{"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"# Brief\nok"}}]}"##;
    let (base, rx) = support::stub_sequence(&[support::body_response(empty), support::body_response(good)]);
    let cfg = support::cfg_with_llm(&base, Some("k".into()));
    let md = mentor::ask(&cfg, "P", None).unwrap().unwrap();
    assert!(md.contains("ok"));
    let _first = support::next_request(&rx);
    let _second = support::next_request(&rx);
}

#[test]
fn two_empty_replies_say_the_budget_ran_out() {
    let empty = r##"{"choices":[{"finish_reason":"length","message":{"role":"assistant","content":""}}]}"##;
    let (base, _rx) = support::stub_sequence(&[support::body_response(empty), support::body_response(empty)]);
    let cfg = support::cfg_with_llm(&base, Some("k".into()));
    let err = mentor::ask(&cfg, "P", None).unwrap_err();
    assert!(err.to_string().contains("empty reply"));
}
