use crate::cabal;
use crate::config::Config;
use crate::error::AppError;

/// Regenerate the files `aoc` owns from what is actually on disk.
pub fn run(cfg: &Config) -> Result<(), AppError> {
    let days = cabal::discover(&cfg.kt_dir())?;
    let path = cabal::write(&cfg.kt_dir(), &days)?;
    println!("{}: {} day(s)", path.display(), days.len());
    Ok(())
}
