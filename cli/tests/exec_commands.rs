mod support;

use support::*;

#[test]
fn run_uses_the_haskell_dir_and_cabal_argv() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "cabal", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["run", "1"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "cabal run day01\nhaskell\n");
}

#[test]
fn python_test_runs_pytest_in_the_python_dir() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "4", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "python", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["test", "4", "--lang", "py"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "python -m pytest test_day04.py -v\npython\n");
}

#[test]
fn failing_child_exit_code_is_propagated() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    fake_program_exiting(repo.path(), "cabal", 7);
    aoc_with_fake_path(repo.path(), repo.path()).args(["run", "1"]).assert().code(7);
}

#[test]
fn repl_targets_the_solution_module() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "6", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "cabal", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["repl", "6"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "cabal repl Day06.Solution\nhaskell\n");
}
