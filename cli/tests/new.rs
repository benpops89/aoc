mod support;

use predicates::prelude::*;
use support::*;

#[test]
fn offline_new_scaffolds_and_writes_no_inputs() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    assert!(repo.path().join("kotlin/src/main/kotlin/Day01.kt").exists());
    assert!(repo.path().join("kotlin/build.gradle.kts").exists());
    assert!(!repo.path().join("haskell").exists());
    assert!(!repo.path().join("inputs/2026/day01/input.txt").exists());
    assert!(repo.path().join("inputs/2026/day01/sample.txt").exists());
}

#[test]
fn new_fetches_input_prompt_and_sample() {
    let (base, _rx) = stub_sequence(&[input_body(), page_body(), llm_body()]);
    let repo = repo_with_mise();
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base.clone())
        .env("AOC_LLM_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k")
        .args(["new", "1", "--ai"])
        .assert()
        .success();
    assert_eq!(read(repo.path(), "inputs/2026/day01/input.txt"), "1\n2\n");
    assert!(read(repo.path(), "inputs/2026/day01/prompt.md").contains("--- Day 1"));
    assert_eq!(read(repo.path(), "inputs/2026/day01/sample.txt"), "1\n2\n");
    assert!(read(repo.path(), "inputs/2026/day01/mentor.md").contains("# Day 01 mentor"));
}

#[test]
fn new_keeps_existing_sample_and_input() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/input.txt"), "MINE").unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/sample.txt"), "SAMPLE").unwrap();
    let (base, _rx) = stub_sequence(&[page_body(), llm_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k")
        .args(["new", "1"])
        .assert()
        .success();
    assert_eq!(read(repo.path(), "inputs/2026/day01/input.txt"), "MINE");
    assert_eq!(read(repo.path(), "inputs/2026/day01/sample.txt"), "SAMPLE");
}

#[test]
fn zero_byte_input_and_whitespace_sample_are_treated_as_missing() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/input.txt"), "").unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/sample.txt"), "\n  \n").unwrap();
    let (base, _rx) = stub_sequence(&[input_body(), page_body(), llm_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k")
        .args(["new", "1", "--ai"])
        .assert()
        .success();
    assert_eq!(read(repo.path(), "inputs/2026/day01/input.txt"), "1\n2\n");
    assert_eq!(read(repo.path(), "inputs/2026/day01/sample.txt"), "1\n2\n");
}

#[test]
fn unusable_day_exits_2_with_a_reason() {
    let failing = "HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n";
    let (base, _rx) = stub_sequence(&[failing, failing]);
    let repo = repo_with_mise();
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["new", "3"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("AOC_SESSION"));
    assert!(repo.path().join("python/day03.py").exists());
}

#[test]
fn already_fetched_day_survives_a_network_blip() {
    let (base, _rx) = stub("HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day03")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day03/input.txt"), "IN").unwrap();
    std::fs::write(repo.path().join("inputs/2026/day03/prompt.md"), "PROMPT").unwrap();
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["new", "3"])
        .assert()
        .success();
}

#[test]
fn mentor_failure_warns_but_succeeds() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", "http://127.0.0.1:1")
        .args(["new", "1", "--ai"])
        .assert()
        .success()
        .stderr(predicate::str::contains("mentor"));
}

#[test]
fn offline_new_never_calls_the_mentor() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    let (base, rx) = stub(llm_body());
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["new", "1", "--offline"])
        .assert()
        .success();
    assert!(
        rx.recv_timeout(std::time::Duration::from_millis(500)).is_err(),
        "an offline run must not call the mentor"
    );
}

#[test]
fn new_does_not_call_the_model_by_default() {
    let repo = repo_with_mise();
    // A third canned reply is waiting for the model; today the mentor takes it and
    // writes mentor.md, which is exactly what this test forbids.
    let (base, _rx) = stub_sequence(&[input_body(), page_body(), llm_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base.clone())
        .env("AOC_LLM_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k")
        .args(["new", "1"])
        .assert()
        .success();
    assert!(!repo.path().join("inputs/2026/day01/mentor.md").exists());
}

#[test]
fn new_with_ai_writes_the_mentor_brief() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_body(), llm_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base.clone())
        .env("AOC_LLM_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k")
        .args(["new", "1", "--ai"])
        .assert()
        .success();
    assert!(read(repo.path(), "inputs/2026/day01/mentor.md").contains("# Day 01 mentor"));
}

#[test]
fn force_rewrites_templates_but_not_inputs() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::write(repo.path().join("kotlin/src/main/kotlin/Day01.kt"), "// solved").unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/sample.txt"), "KEEP").unwrap();
    aoc_cmd(repo.path())
        .args(["new", "1", "--offline", "--force"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("replaced").and(predicate::str::contains("Day01.kt")),
        );
    assert!(!read(repo.path(), "kotlin/src/main/kotlin/Day01.kt").contains("// solved"));
    assert_eq!(read(repo.path(), "inputs/2026/day01/sample.txt"), "KEEP");
}

#[test]
fn new_reports_which_parts_the_page_offers() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["new", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Part Two unlocked"));
}

#[test]
fn new_seeds_the_sample_answer_from_the_puzzle() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_answer_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["new", "7"])
        .assert()
        .success()
        .stdout(predicate::str::contains("expected sample answers written"));
    assert!(read(repo.path(), "python/test_day07.py").contains("== 24000"));
    assert!(read(repo.path(), "kotlin/src/test/kotlin/Day07Test.kt").contains("assertEquals(24000,"));
}

#[test]
fn the_prompt_is_fetched_even_when_the_session_is_missing() {
    let repo = repo_with_mise();
    let (base, _rx) = stub(page_answer_body());
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_USER_AGENT", "ua")
        .env_remove("AOC_SESSION")
        .args(["new", "7"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("AOC_SESSION"));
    assert!(read(repo.path(), "inputs/2026/day07/prompt.md").contains("Day 7"));
    assert!(read(repo.path(), "python/test_day07.py").contains("== 24000"));
}

#[test]
fn a_two_part_page_seeds_both_tests_and_the_extended_sample() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_two_parts_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base)
        .env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua")
        .args(["new", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Part Two unlocked"));
    let py = read(repo.path(), "python/test_day01.py");
    assert!(py.contains("assert part1(sample) == 8"));
    assert!(py.contains("test_part2_sample") && py.contains("== 16"));
    assert_eq!(read(repo.path(), "inputs/2026/day01/sample2.txt"), "3\n5\n7\n");
}
