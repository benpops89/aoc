use aoc::cli::Day;
use aoc::render::{self, Ctx};

#[test]
fn scaffold_creates_four_files() {
    let repo = tempfile::tempdir().unwrap();
    let s = render::scaffold(repo.path(), &Ctx::new(2026, Day::new(1)), false).unwrap();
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
    render::scaffold(repo.path(), &Ctx::new(2026, Day::new(1)), false).unwrap();
    let path = repo.path().join("kotlin/src/main/kotlin/Day01.kt");
    std::fs::write(&path, "// mine").unwrap();
    let s = render::scaffold(repo.path(), &Ctx::new(2026, Day::new(1)), false).unwrap();
    assert!(s.created.is_empty());
    assert_eq!(s.skipped.len(), 4);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "// mine");
}

#[test]
fn force_replaces_and_reports() {
    let repo = tempfile::tempdir().unwrap();
    let ctx = Ctx::new(2026, Day::new(1));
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
    render::scaffold(repo.path(), &Ctx::new(2026, Day::new(1)), false).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/test_day01.py")).unwrap();
    let kt = std::fs::read_to_string(repo.path().join("kotlin/src/test/kotlin/Day01Test.kt"))
        .unwrap();
    assert_eq!(py.matches("def test_").count(), 1);
    assert_eq!(kt.matches("@Test").count(), 1);
    assert!(py.contains("# add a boundary case"));
    assert!(kt.contains("// add a boundary case"));
}

#[test]
fn an_answer_from_the_puzzle_replaces_todo_in_the_tests() {
    let repo = tempfile::tempdir().unwrap();
    let ctx = Ctx::with_answers(2026, Day::new(7), Some("24000"), None::<String>);
    render::scaffold(repo.path(), &ctx, false).unwrap();
    render::apply_answer(repo.path(), &ctx).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/test_day07.py")).unwrap();
    let kt = std::fs::read_to_string(repo.path().join("kotlin/src/test/kotlin/Day07Test.kt")).unwrap();
    assert!(py.contains("assert part1(sample) == 24000"));
    assert!(kt.contains("assertEquals(24000, part1(sample))"));
}

#[test]
fn a_word_answer_is_quoted() {
    let repo = tempfile::tempdir().unwrap();
    let ctx = Ctx::with_answers(2026, Day::new(8), Some("mzfs"), None::<String>);
    render::scaffold(repo.path(), &ctx, false).unwrap();
    render::apply_answer(repo.path(), &ctx).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/test_day08.py")).unwrap();
    assert!(py.contains("assert part1(sample) == \"mzfs\""));
}

#[test]
fn an_edited_test_is_never_re_seeded() {
    let repo = tempfile::tempdir().unwrap();
    let plain = Ctx::new(2026, Day::new(9));
    render::scaffold(repo.path(), &plain, false).unwrap();
    let path = repo.path().join("python/test_day09.py");
    std::fs::write(&path, "# mine").unwrap();
    let written = render::apply_answer(repo.path(), &Ctx::with_answers(2026, Day::new(9), Some("5"), None::<String>)).unwrap();
    assert!(!written.iter().any(|p| p.ends_with("test_day09.py")));
    assert_eq!(std::fs::read_to_string(path).unwrap(), "# mine");
}

#[test]
fn the_solution_prints_part_one_then_part_two_when_it_exists() {
    let repo = tempfile::tempdir().unwrap();
    render::scaffold(repo.path(), &Ctx::new(2026, Day::new(1)), false).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/day01.py")).unwrap();
    let kt = std::fs::read_to_string(repo.path().join("kotlin/src/main/kotlin/Day01.kt")).unwrap();
    assert!(py.contains("print(part1(raw))") && py.contains("NotImplementedError"));
    assert!(kt.contains("println(part1(raw))") && kt.contains("NotImplementedError"));
    assert!(!py.contains("part 1:") && !kt.contains("part 1:"));
}

#[test]
fn part_two_gets_its_own_test_once_its_answer_is_known() {
    let repo = tempfile::tempdir().unwrap();
    let ctx = Ctx::with_answers(2026, Day::new(1), Some("8"), Some("16"));
    render::scaffold(repo.path(), &ctx, false).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/test_day01.py")).unwrap();
    let kt = std::fs::read_to_string(repo.path().join("kotlin/src/test/kotlin/Day01Test.kt")).unwrap();
    assert!(py.contains("def test_part2_sample"));
    assert!(py.contains("== 16"));
    assert!(kt.contains("part2OnTheSample"));
    assert!(kt.contains("assertEquals(16,"));
}

#[test]
fn a_seeded_test_still_accepts_the_part_two_addendum() {
    let repo = tempfile::tempdir().unwrap();
    let one = Ctx::with_answers(2026, Day::new(1), Some("8"), None::<String>);
    render::scaffold(repo.path(), &one, false).unwrap();
    render::apply_answer(repo.path(), &one).unwrap();
    let two = Ctx::with_answers(2026, Day::new(1), Some("8"), Some("16"));
    let written = render::apply_answer(repo.path(), &two).unwrap();
    assert!(written.iter().any(|p| p.ends_with("test_day01.py")));
    let py = std::fs::read_to_string(repo.path().join("python/test_day01.py")).unwrap();
    assert!(py.contains("test_part2_sample") && py.contains("== 16"));
}
