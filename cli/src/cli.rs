use std::fmt;
use std::str::FromStr;

use clap::{Args, Parser, Subcommand};

use crate::error::AppError;

/// A day of Advent of Code, 1 to 25.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(u8);

impl Day {
    pub fn new(n: u8) -> Self {
        assert!((1..=25).contains(&n), "day out of range: {n}");
        Day(n)
    }

    pub fn n(self) -> u8 {
        self.0
    }

    /// Zero-padded, as used by paths, module names and file stems.
    pub fn dd(self) -> String {
        format!("{:02}", self.0)
    }
}

impl FromStr for Day {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let n: u8 = s
            .trim()
            .parse()
            .map_err(|_| AppError::usage(format!("`{s}` is not a day number (1-25)")))?;
        if !(1..=25).contains(&n) {
            return Err(AppError::usage(format!("day {n} is out of range (1-25)")));
        }
        Ok(Day(n))
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    One,
    Two,
}

impl Part {
    pub fn level(self) -> &'static str {
        match self {
            Part::One => "1",
            Part::Two => "2",
        }
    }
}

impl FromStr for Part {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "1" => Ok(Part::One),
            "2" => Ok(Part::Two),
            other => Err(AppError::usage(format!("`{other}` is not a part (1 or 2)"))),
        }
    }
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.level())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Kt,
    Py,
}

impl FromStr for Lang {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "kt" => Ok(Lang::Kt),
            "py" => Ok(Lang::Py),
            other => Err(AppError::usage(format!(
                "`{other}` is not a language (kt or py)"
            ))),
        }
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Lang::Kt => "kt",
            Lang::Py => "py",
        })
    }
}


#[derive(Debug, Parser)]
#[command(name = "aoc", version, about = "Advent of Code harness")]
pub struct Cli {
    #[command(flatten)]
    pub global: Global,
    #[command(subcommand)]
    pub command: Command,
}

/// Flags accepted before or after any subcommand.
#[derive(Debug, Args)]
pub struct Global {
    /// Target language: kt or py.
    #[arg(short = 'l', long, global = true, value_name = "kt|py")]
    pub lang: Option<Lang>,
    /// Puzzle year (defaults to the current local year).
    #[arg(short = 'y', long, global = true, value_name = "YYYY")]
    pub year: Option<i32>,
    /// Skip every network call.
    #[arg(long, global = true)]
    pub offline: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Scaffold a day: files, input, prompt, mentor brief.
    New {
        day: Day,
        /// Skip the LLM mentor briefing.
        #[arg(long)]
        no_ai: bool,
    },
    /// Run the day's solution.
    Run { day: Day },
    /// Run the day's tests.
    Test { day: Day },
    /// Open a REPL for the day.
    Repl { day: Day },
    /// Submit an answer to Advent of Code.
    Submit {
        day: Day,
        part: Part,
        answer: String,
    },
    /// Re-run the mentor briefing for an existing prompt.
    Mentor {
        day: Day,
        /// Also review the day's current solution.
        #[arg(long)]
        review: bool,
    },
    /// Regenerate the generated project files from what is on disk.
    Sync,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_accepts_bare_and_padded() {
        assert_eq!("1".parse::<Day>().unwrap().dd(), "01");
        assert_eq!("01".parse::<Day>().unwrap().n(), 1);
        assert_eq!("25".parse::<Day>().unwrap().n(), 25);
    }

    #[test]
    fn day_rejects_out_of_range_and_junk() {
        assert!("0".parse::<Day>().is_err());
        assert!("26".parse::<Day>().is_err());
        assert!("01x".parse::<Day>().is_err());
    }

    #[test]
    fn part_and_lang_parse() {
        assert_eq!("2".parse::<Part>().unwrap().level(), "2");
        assert_eq!("py".parse::<Lang>().unwrap().to_string(), "py");
        assert_eq!("kt".parse::<Lang>().unwrap().to_string(), "kt");
        assert!("hs".parse::<Lang>().is_err());
        assert!("rs".parse::<Lang>().is_err());
        assert!("3".parse::<Part>().is_err());
    }
}
