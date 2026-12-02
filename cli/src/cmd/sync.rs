use crate::gradle;
use crate::config::Config;
use crate::error::AppError;

/// Regenerate the files `aoc` owns from what is actually on disk.
pub fn run(cfg: &Config) -> Result<(), AppError> {
    let days = gradle::discover(&cfg.kt_dir())?;
    let paths = gradle::write(&cfg.kt_dir(), &days)?;
    println!("{}: {} day(s)", paths[0].display(), days.len());
    Ok(())
}
