use predicates::prelude::*;

mod support;

use support::*;

#[test]
fn run_uses_the_kotlin_dir_and_gradle_argv() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["run", "1", "--lang", "kt"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "gradle -q runDay01\nkotlin\n");
}

#[test]
fn python_test_runs_pytest_in_the_python_dir() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "4", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "python", &log);
    aoc_with_fake_path(repo.path(), repo.path())
        .args(["test", "4", "--lang", "py"])
        .assert()
        .success();
    assert_eq!(read(repo.path(), "calls.log"), "python -m pytest test_day04.py -v\npython\n");
}

#[test]
fn kotlin_test_filters_to_the_day() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "4", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["test", "4", "--lang", "kt"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "gradle test --tests Day04Test\nkotlin\n");
}

#[test]
fn failing_child_exit_code_is_propagated() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    fake_program_exiting(repo.path(), "gradle", 7);
    aoc_with_fake_path(repo.path(), repo.path()).args(["run", "1", "--lang", "kt"]).assert().code(7);
}

#[test]
fn repl_compiles_then_opens_kotlinc() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    fake_program(repo.path(), "kotlinc", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["repl", "1", "--lang", "kt"]).assert().success();
    assert_eq!(
        read(repo.path(), "calls.log"),
        "gradle compileKotlin\nkotlin\nkotlinc -i -cp build/classes/kotlin/main\nkotlin\n"
    );
}

#[test]
fn a_compile_failure_stops_the_repl_and_keeps_its_code() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    fake_program_exiting(repo.path(), "gradle", 2);
    aoc_with_fake_path(repo.path(), repo.path()).args(["repl", "1", "--lang", "kt"]).assert().code(2);
}

#[test]
fn a_missing_day_source_is_refused_without_spawning_gradle() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).arg("sync").assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    aoc_with_fake_path(repo.path(), repo.path())
        .args(["run", "9"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("aoc new 9"));
    assert!(!log.exists(), "gradle must not run for a day with no source");
}

#[test]
fn passing_tests_nudge_towards_part_two() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "4", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day04")).unwrap();
    std::fs::write(
        repo.path().join("inputs/2026/day04/prompt.md"),
        "## --- Day 4: X ---\n\ntext",
    )
    .unwrap();
    fake_program(repo.path(), "gradle", &repo.path().join("calls.log"));
    aoc_with_fake_path(repo.path(), repo.path())
        .args(["test", "4", "--lang", "kt"])
        .assert()
        .success()
        .stderr(predicate::str::contains("run `aoc new 4`"));
}

#[test]
fn a_day_with_no_prompt_gets_no_nudge() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "5", "--offline"]).assert().success();
    fake_program(repo.path(), "gradle", &repo.path().join("calls.log"));
    aoc_with_fake_path(repo.path(), repo.path())
        .args(["test", "5", "--lang", "kt"])
        .assert()
        .success()
        .stderr(predicate::str::contains("aoc new").not());
}
