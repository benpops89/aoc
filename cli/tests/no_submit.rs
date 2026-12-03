use predicates::prelude::*;

#[test]
fn submit_is_not_a_command() {
    assert_cmd::Command::cargo_bin("aoc")
        .unwrap()
        .args(["submit", "1", "1", "42"])
        .assert()
        .failure()
        .stderr(
            predicates::str::contains("unrecognized subcommand")
                .or(predicates::str::contains("unexpected argument")),
        );
}
