use crate::cli::Day;
use crate::config::Config;
use crate::error::AppError;
use crate::runner::{self, Task};

pub fn run(cfg: &Config, day: Day) -> Result<(), AppError> {
    execute(cfg, day, Task::Run)
}

pub fn test(cfg: &Config, day: Day) -> Result<(), AppError> {
    execute(cfg, day, Task::Test)
}

pub fn repl(cfg: &Config, day: Day) -> Result<(), AppError> {
    for invocation in runner::repl_invocations(cfg.lang, &cfg.kt_dir(), &cfg.py_dir(), day) {
        let code = runner::exec(&invocation)?;
        if code != 0 {
            return Err(AppError::child(code));
        }
    }
    Ok(())
}

/// Stream the child's output and keep its exit code.
fn execute(cfg: &Config, day: Day, task: Task) -> Result<(), AppError> {
    let invocation = runner::invocation(task, cfg.lang, &cfg.kt_dir(), &cfg.py_dir(), day);
    let code = runner::exec(&invocation)?;
    if code == 0 { Ok(()) } else { Err(AppError::child(code)) }
}
