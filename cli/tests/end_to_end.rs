mod support;

use predicates::prelude::*;
use support::*;

#[test]
fn a_whole_day_works_from_a_nested_directory() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("python")).unwrap();

    // 1. Scaffold from inside python/.
    aoc_cmd(&repo.path().join("python"))
        .args(["new", "1", "--offline"])
        .assert()
        .success()
        .stdout(predicate::str::contains("4 file(s) created"));
    assert!(repo.path().join("kotlin/src/main/kotlin/Day01.kt").exists());
    assert!(repo.path().join("python/day01.py").exists());

    // 2. Regenerate the Cabal file from disk.
    aoc_cmd(repo.path()).arg("sync").assert().success();
    assert!(read(repo.path(), "kotlin/build.gradle.kts").contains("runDay01"));

    // 3. Run the day through a fake gradle, still from python/.
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    aoc_with_fake_path(&repo.path().join("python"), repo.path())
        .args(["run", "1", "--lang", "kt"])
        .assert()
        .success();
    assert_eq!(read(repo.path(), "calls.log"), "gradle -q runDay01\nkotlin\n");

    // 4. Re-running new keeps every user file.
    aoc_cmd(repo.path())
        .args(["new", "1", "--offline"])
        .assert()
        .success()
        .stdout(predicate::str::contains("0 file(s) created"));
}
