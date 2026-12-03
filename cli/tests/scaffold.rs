use aoc::cli::Day;
use aoc::render::{self, Ctx};

#[test]
fn scaffold_creates_four_files() {
    let repo = tempfile::tempdir().unwrap();
    let s = render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }, false).unwrap();
    assert_eq!(s.created.len(), 4);
    assert!(repo.path().join("kotlin/src/main/kotlin/Day01.kt").exists());
    assert!(repo.path().join("kotlin/src/test/kotlin/Day01Test.kt").exists());
    assert!(repo.path().join("python/day01.py").exists());
    assert!(repo.path().join("python/test_day01.py").exists());
    assert!(!repo.path().join("haskell").exists());
}

#[test]
fn scaffold_never_overwrites() {
    let repo = tempfile::tempdir().unwrap();
    render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }, false).unwrap();
    let path = repo.path().join("kotlin/src/main/kotlin/Day01.kt");
    std::fs::write(&path, "// mine").unwrap();
    let s = render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }, false).unwrap();
    assert!(s.created.is_empty());
    assert_eq!(s.skipped.len(), 4);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "// mine");
}

#[test]
fn force_replaces_and_reports() {
    let repo = tempfile::tempdir().unwrap();
    let ctx = Ctx { year: 2026, day: Day::new(1) };
    render::scaffold(repo.path(), &ctx, false).unwrap();
    std::fs::write(repo.path().join("kotlin/src/main/kotlin/Day01.kt"), "// mine").unwrap();
    let s = render::scaffold(repo.path(), &ctx, true).unwrap();
    assert_eq!(s.replaced.len(), 4);
    assert!(s.created.is_empty() && s.skipped.is_empty());
    assert!(!std::fs::read_to_string(repo.path().join("kotlin/src/main/kotlin/Day01.kt"))
        .unwrap()
        .contains("// mine"));
}

#[test]
fn test_templates_ship_one_sample_test_only() {
    let repo = tempfile::tempdir().unwrap();
    render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }, false).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/test_day01.py")).unwrap();
    let kt = std::fs::read_to_string(repo.path().join("kotlin/src/test/kotlin/Day01Test.kt"))
        .unwrap();
    assert_eq!(py.matches("def test_").count(), 1);
    assert_eq!(kt.matches("@Test").count(), 1);
    assert!(py.contains("# add a boundary case"));
    assert!(kt.contains("// add a boundary case"));
}
