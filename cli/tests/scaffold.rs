use aoc::cli::Day;
use aoc::render::{self, Ctx};

#[test]
fn scaffold_creates_five_files() {
    let repo = tempfile::tempdir().unwrap();
    let s = render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }).unwrap();
    assert_eq!(s.created.len(), 5);
    assert!(repo.path().join("haskell/src/Day01/Solution.hs").exists());
    assert!(repo.path().join("haskell/test/Day01Spec.hs").exists());
    assert!(repo.path().join("haskell/app/Day01.hs").exists());
    assert!(repo.path().join("python/day01.py").exists());
    assert!(repo.path().join("python/test_day01.py").exists());
}

#[test]
fn scaffold_never_overwrites() {
    let repo = tempfile::tempdir().unwrap();
    render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }).unwrap();
    let path = repo.path().join("haskell/src/Day01/Solution.hs");
    std::fs::write(&path, "-- mine").unwrap();
    let s = render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }).unwrap();
    assert!(s.created.is_empty());
    assert_eq!(s.skipped.len(), 5);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "-- mine");
}
