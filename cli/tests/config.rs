use aoc::cli::{Cli, Day, Global, Lang};
use aoc::config;
use clap::Parser;

#[test]
fn finds_root_from_nested_dir() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("mise.toml"), "").unwrap();
    std::fs::create_dir_all(repo.path().join("python/x")).unwrap();
    assert_eq!(
        config::find_root(&repo.path().join("python/x")).unwrap(),
        repo.path()
    );
}

#[test]
fn errors_outside_repo() {
    let dir = tempfile::tempdir().unwrap();
    let err = config::find_root(dir.path()).unwrap_err();
    assert!(err.to_string().contains("mise.toml"));
    assert_eq!(err.exit_code(), 1);
}

#[test]
fn config_paths_for_day() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("mise.toml"), "").unwrap();
    let global = Global {
        lang: None,
        year: Some(2026),
        offline: true,
    };
    let cfg = config::Config::resolve(&global, repo.path(), &|_: &str| None).unwrap();
    assert_eq!(
        cfg.input_txt(Day::new(1)),
        repo.path().join("inputs/2026/day01/input.txt")
    );
    assert_eq!(cfg.input_dir(Day::new(7)), repo.path().join("inputs/2026/day07"));
    assert_eq!(cfg.hs_dir(), repo.path().join("haskell"));
    assert_eq!(cfg.py_dir(), repo.path().join("python"));
}

#[test]
fn cli_rejects_day_26_and_accepts_global_flags_after_subcommand() {
    assert!(Cli::try_parse_from(["aoc", "run", "26"]).is_err());
    let cli = Cli::try_parse_from(["aoc", "run", "1", "--lang", "py", "-y", "2025"]).unwrap();
    assert_eq!(cli.global.lang, Some(Lang::Py));
    assert_eq!(cli.global.year, Some(2025));
}
