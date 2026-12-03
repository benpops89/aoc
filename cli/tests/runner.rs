use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use aoc::cli::{Day, Lang, Part};
use aoc::runner;

fn kt() -> PathBuf {
    PathBuf::from("/repo/kotlin")
}
fn py() -> PathBuf {
    PathBuf::from("/repo/python")
}

#[test]
fn kotlin_invocations_match_the_command_table() {
    let run = runner::invocation(runner::Task::Run, Lang::Kt, &kt(), &py(), Day::new(1), Part::One);
    assert_eq!(
        (run.program.as_str(), run.args.clone(), run.cwd.clone()),
        ("gradle", vec!["-q".to_string(), "runDay01".to_string()], kt())
    );
    let test = runner::invocation(runner::Task::Test, Lang::Kt, &kt(), &py(), Day::new(1), Part::One);
    assert_eq!(test.args, vec!["test", "--tests", "Day01Test"]);
    let repl = runner::invocation(runner::Task::Repl, Lang::Kt, &kt(), &py(), Day::new(1), Part::One);
    assert_eq!(repl.args, vec!["compileKotlin"]);
}

#[test]
fn python_invocations_match_the_command_table() {
    let run = runner::invocation(runner::Task::Run, Lang::Py, &kt(), &py(), Day::new(7), Part::One);
    assert_eq!(
        (run.program.as_str(), run.args, run.cwd),
        ("python", vec!["day07.py".to_string()], py())
    );
    let test = runner::invocation(runner::Task::Test, Lang::Py, &kt(), &py(), Day::new(7), Part::One);
    assert_eq!(test.args, vec!["-m", "pytest", "test_day07.py", "-v"]);
    let repl = runner::invocation(runner::Task::Repl, Lang::Py, &kt(), &py(), Day::new(7), Part::One);
    assert_eq!(repl.args, vec!["-i", "day07.py"]);
}

#[test]
fn exec_propagates_a_failing_child_code() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("fake-cabal");
    std::fs::write(&script, "#!/bin/sh\nexit 7\n").unwrap();
    let mut perms = std::fs::metadata(&script).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&script, perms).unwrap();
    let invocation = runner::Invocation {
        program: script.display().to_string(),
        args: vec![],
        cwd: dir.path().into(),
    };
    assert_eq!(runner::exec(&invocation).unwrap(), 7);
}

#[test]
fn exec_reports_a_missing_program_as_3() {
    let invocation = runner::Invocation {
        program: "definitely-not-installed".into(),
        args: vec![],
        cwd: "/".into(),
    };
    assert_eq!(runner::exec(&invocation).unwrap_err().exit_code(), 3);
}

#[test]
fn kotlin_repl_compiles_before_the_kotlinc_repl() {
    let kt = PathBuf::from("/repo/kotlin");
    let py = PathBuf::from("/repo/python");
    let invocations = runner::repl_invocations(Lang::Kt, &kt, &py, Day::new(1));
    assert_eq!(invocations.len(), 2);
    assert_eq!(
        (invocations[0].program.as_str(), invocations[0].args.clone()),
        ("gradle", vec!["compileKotlin".to_string()])
    );
    assert_eq!(invocations[1].program, "kotlinc");
    assert!(invocations[1].args.iter().any(|a| a.ends_with("build/classes/kotlin/main")));
    assert_eq!(runner::repl_invocations(Lang::Py, &kt, &py, Day::new(1)).len(), 1);
}

#[test]
fn part_two_is_passed_to_the_solution() {
    let kt = PathBuf::from("/repo/kotlin");
    let py = PathBuf::from("/repo/python");
    let hs_style = runner::invocation(runner::Task::Run, Lang::Kt, &kt, &py, Day::new(1), Part::Two);
    assert_eq!(hs_style.args, vec!["-q", "runDay01", "--args=2"]);
    let python = runner::invocation(runner::Task::Run, Lang::Py, &kt, &py, Day::new(1), Part::Two);
    assert_eq!(python.args, vec!["day01.py", "2"]);
    let part_one = runner::invocation(runner::Task::Run, Lang::Py, &kt, &py, Day::new(1), Part::One);
    assert_eq!(part_one.args, vec!["day01.py"]);
}
