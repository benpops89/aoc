mod support;

use predicates::prelude::*;
use support::*;

#[test]
fn review_writes_a_separate_run_file_for_python() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::write(repo.path().join("python/day01.py"), "def part1(d):\n    return 1\n").unwrap();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    let (base, rx) = stub_llm(include_str!("fixtures/review_python.md"));
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["review", "1", "--lang", "py"])
        .assert()
        .success()
        .stdout(predicate::str::contains("lookup"));
    let out = read(repo.path(), "python/day01_review.py");
    assert!(out.contains("part1_optimised"));
    assert!(out.contains("__main__"));
    assert_eq!(read(repo.path(), "python/day01.py"), "def part1(d):\n    return 1\n");
    assert!(next_request(&rx).contains("def part1"));
}

#[test]
fn the_review_prose_is_kept_next_to_the_day() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = stub_llm(include_str!("fixtures/review_python.md"));
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["review", "1", "--lang", "py"])
        .assert()
        .success();
    let prose = read(repo.path(), "python/day01_review.md");
    assert!(prose.contains("# Day 01 review"));
    assert!(prose.contains("O(n²)") || prose.contains("lookup"));
}

#[test]
fn review_writes_a_kotlin_file_that_the_build_ignores() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "3", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day03")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day03/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = stub_llm(include_str!("fixtures/review_kotlin.md"));
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["review", "3", "--lang", "kt"])
        .assert()
        .success();
    assert!(read(repo.path(), "kotlin/src/main/kotlin/Day03Review.kt").contains("part1Optimised"));
    assert!(read(repo.path(), "kotlin/src/main/kotlin/Day03Review.md").contains("# Day 03 review"));
    assert!(read(repo.path(), "kotlin/build.gradle.kts").contains("runDay03Review"));
    assert!(read(repo.path(), "kotlin/build.gradle.kts").contains("kotlin.exclude(\"**/Day*Review.kt\")"));
}

#[test]
fn a_reply_without_code_fails_without_writing() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = stub_llm("Prose only, no fenced block.");
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["review", "1"])
        .assert()
        .code(2);
    assert!(!repo.path().join("python/day01_review.py").exists());
}

#[test]
fn review_without_a_solution_names_the_new_command() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .args(["review", "1"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("aoc new 1"));
}
