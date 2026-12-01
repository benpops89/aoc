#[test]
fn version_and_help_run() {
    assert_cmd::Command::cargo_bin("aoc")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicates::str::contains("aoc"));
    assert_cmd::Command::cargo_bin("aoc")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::contains("Usage"));
}
