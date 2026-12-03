mod support;

use predicates::prelude::*;
use support::*;

#[test]
fn sync_regenerates_the_gradle_file_from_disk() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    assert!(read(repo.path(), "kotlin/build.gradle.kts").contains("runDay01"));
    std::fs::remove_file(repo.path().join("kotlin/src/main/kotlin/Day01.kt")).unwrap();
    aoc_cmd(repo.path()).arg("sync").assert().success();
    assert!(!read(repo.path(), "kotlin/build.gradle.kts").contains("runDay01"));
}

#[test]
fn mentor_rewrites_mentor_md_from_existing_prompt() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day02")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day02/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = stub_llm(include_str!("fixtures/mentor_response.json"));
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["mentor", "2"])
        .assert()
        .success();
    assert!(read(repo.path(), "inputs/2026/day02/mentor.md").contains("Grid constraints"));
}

#[test]
fn mentor_without_a_prompt_says_which_command_to_run_first() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .args(["mentor", "2"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("aoc new 2"));
}

#[test]
fn review_mode_includes_the_python_solution() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "2", "--offline"]).assert().success();
    std::fs::write(repo.path().join("python/day02.py"), "def part1(d):\n    return 1\n").unwrap();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day02")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day02/prompt.md"), "PUZZLE").unwrap();
    let (base, rx) = stub_llm(include_str!("fixtures/mentor_response.json"));
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["mentor", "2", "--review", "--lang", "py"])
        .assert()
        .success();
    assert!(next_request(&rx).contains("def part1"));
}

#[test]
fn review_mode_includes_the_kotlin_solution() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "2", "--offline"]).assert().success();
    std::fs::write(
        repo.path().join("kotlin/src/main/kotlin/Day02.kt"),
        "fun part1(input: String): Int = 1\n",
    )
    .unwrap();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day02")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day02/prompt.md"), "PUZZLE").unwrap();
    let (base, rx) = stub_llm(include_str!("fixtures/mentor_response.json"));
    aoc_cmd(repo.path())
        .env("AOC_LLM_API_KEY", "k")
        .env("AOC_LLM_BASE_URL", base)
        .args(["mentor", "2", "--review", "--lang", "kt"])
        .assert()
        .success();
    assert!(next_request(&rx).contains("fun part1"));
}
