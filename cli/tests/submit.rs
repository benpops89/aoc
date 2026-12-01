mod support;

use predicates::prelude::*;
use support::*;

fn answer_page(fixture: &str) -> &'static str {
    body_response(fixture)
}

#[test]
fn correct_part_one_appends_part_two_to_prompt_md() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    let prompt = repo.path().join("inputs/2026/day01/prompt.md");
    std::fs::write(&prompt, "--- Day 1 ---").unwrap();
    let (base, rx) = stub(answer_page(include_str!("fixtures/answer_correct.html")));
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "42"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("right answer")
                .and(predicate::str::contains("aoc mentor 1")),
        );
    let after = std::fs::read_to_string(&prompt).unwrap();
    assert!(after.starts_with("--- Day 1 ---") && after.contains("Part Two"));
    assert!(next_request(&rx).contains("answer=42"));
}

#[test]
fn wrong_answer_exits_4_and_says_so() {
    let repo = repo_with_mise();
    let (base, _rx) = stub(answer_page(include_str!("fixtures/answer_wrong.html")));
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "7"])
        .assert()
        .code(4)
        .stdout(predicate::str::contains("not the right answer"));
}

#[test]
fn too_soon_exits_5_and_prints_the_wait() {
    let repo = repo_with_mise();
    let (base, _rx) = stub(answer_page(include_str!("fixtures/answer_too_soon.html")));
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "7"])
        .assert()
        .code(5)
        .stdout(predicate::str::contains("2s"));
}

#[test]
fn correct_day25_submit_does_not_touch_prompt_md() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "25", "--offline"]).assert().success();
    let prompt = repo.path().join("inputs/2026/day25/prompt.md");
    std::fs::write(&prompt, "--- Day 25 ---").unwrap();
    let (base, _rx) = stub(answer_page(include_str!("fixtures/answer_correct_day25.html")));
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["submit", "25", "1", "5"])
        .assert()
        .success();
    assert_eq!(std::fs::read_to_string(&prompt).unwrap(), "--- Day 25 ---");
}

#[test]
fn answer_is_trimmed_before_submission() {
    let repo = repo_with_mise();
    let (base, rx) = stub(answer_page(include_str!("fixtures/answer_wrong.html")));
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "  7\n"])
        .assert()
        .code(4);
    let request = next_request(&rx);
    assert!(request.contains("answer=7"));
    assert!(!request.contains("answer=%20") && !request.contains("answer=+"));
}
