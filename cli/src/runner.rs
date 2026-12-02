use std::path::{Path, PathBuf};

use crate::cli::{Day, Lang};
use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Run,
    Test,
    Repl,
}

/// A child process: what to run, with which arguments, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

/// The command table: Gradle in `kotlin/`, `python`/`pytest` in `python/`.
pub fn invocation(task: Task, lang: Lang, kt_dir: &Path, py_dir: &Path, day: Day) -> Invocation {
    let dd = day.dd();
    let (program, args, cwd) = match (lang, task) {
        (Lang::Kt, Task::Run) => ("gradle", vec!["-q".to_string(), format!("runDay{dd}")], kt_dir),
        (Lang::Kt, Task::Test) => (
            "gradle",
            vec!["test".to_string(), "--tests".to_string(), format!("Day{dd}Test")],
            kt_dir,
        ),
        (Lang::Kt, Task::Repl) => ("gradle", vec!["compileKotlin".to_string()], kt_dir),
        (Lang::Py, Task::Run) => ("python", vec![format!("day{dd}.py")], py_dir),
        (Lang::Py, Task::Test) => (
            "python",
            vec![
                "-m".to_string(),
                "pytest".to_string(),
                format!("test_day{dd}.py"),
                "-v".to_string(),
            ],
            py_dir,
        ),
        (Lang::Py, Task::Repl) => ("python", vec!["-i".to_string(), format!("day{dd}.py")], py_dir),
    };
    Invocation {
        program: program.to_string(),
        args,
        cwd: cwd.to_path_buf(),
    }
}

/// Run it with inherited stdio and hand back its exit code. A child that could not
/// start is an `AppError::Spawn` (exit 3); a child that failed keeps its own code.
pub fn exec(invocation: &Invocation) -> Result<i32, AppError> {
    let status = std::process::Command::new(&invocation.program)
        .args(&invocation.args)
        .current_dir(&invocation.cwd)
        .status()
        .map_err(|err| {
            AppError::spawn(format!(
                "cannot run `{}` in {}: {err}",
                invocation.program,
                invocation.cwd.display()
            ))
        })?;
    Ok(status.code().unwrap_or(3))
}
