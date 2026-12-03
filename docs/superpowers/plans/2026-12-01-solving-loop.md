# Solving-Loop Rework Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remove answer submission, make the mentor opt-in, add `--force`, drop the edge-case placeholders, and add `aoc review` — so the CLI fits the loop "solve first, ask for help only when stuck".

**Architecture:** Deletions first (submit and its verdict machinery), then the `new` flag change, then the template trim, then the one new command (`review`) built on the existing mentor HTTP client, then the two local hints, then docs. No layout changes: `python/day<dd>.py` and `kotlin/src/main/kotlin/Day<dd>.kt` stay where they are.

**Tech Stack:** unchanged — Rust `aoc`, `ureq`, `scraper`/`htmd`, Kotlin/Gradle, Python/pytest.

**Spec:** `docs/superpowers/specs/2026-12-01-aoc-harness-design.md`, Amendment 2.

## Global Constraints

- Exit codes after this work: `0` ok · `1` usage or local I/O · `2` network or AoC auth · `3` child not spawned · otherwise the child's own code. Codes 4 and 5 no longer exist.
- `aoc new` never calls the model unless `--ai` is passed. `--no-ai` is gone.
- `aoc new --force` re-renders only the four template files; `input.txt`, `prompt.md` and `sample.txt` are never overwritten by it.
- Templates contain exactly one test per language (the sample test) and one comment naming where an edge case goes.
- `aoc review <day>` writes only `python/day<dd>_review.py` or `kotlin/src/main/kotlin/Day<dd>Review.kt`, and prints its prose to stdout.
- Generated review files carry: a header comment naming day, language, model and timestamp; the model's functions; a CLI-generated `main` printing both parts.
- `mentor` may never emit solution code; `review` may, and is the only command that may.
- No test may touch the network, a real cookie, or a real `gradle`/`kotlinc`/`python`.

## Review Focus

- Someone with `aoc submit` in their muscle memory: it must fail as an unknown subcommand with clap's own message, not a panic or a silent no-op.
- A `--force` run on a half-solved day: it replaces `Day01.kt`/`day01.py` and must say which paths it clobbered, and must leave `input.txt` and `prompt.md` alone.
- A model reply with prose but no fenced block, or with two fenced blocks: the command must not write half a file.
- `aoc review` for a day whose solution file does not exist: clear message naming `aoc new <day>`, no model call.
- `aoc test` on a day with no `prompt.md` at all (offline scaffold): no hint, no error, tests still run.

---

### Task 1: Remove submission and its verdict machinery

**Files:**
- Delete: `cli/src/cmd/submit.rs`, `cli/tests/submit.rs`, `cli/tests/fixtures/answer_*.html`
- Modify: `cli/src/cli.rs`, `cli/src/main.rs`, `cli/src/cmd/mod.rs`, `cli/src/error.rs`, `cli/src/fetch.rs`, `cli/src/prompt.rs`, `cli/tests/fetch_stub.rs`, `cli/tests/mentor_stub.rs` (fixtures only if referenced)
- Create: `cli/tests/no_submit.rs`

**Interfaces:**
- Produces: no `Command::Submit`; `AppError` loses `Rejected` and `TooSoon`; `fetch::Client` keeps `input` and `page` only; `prompt` keeps `to_markdown_parts`, `to_prompt_md`, `first_code_block` only.

- [ ] **Step 1: Write the failing test**

```rust
// cli/tests/no_submit.rs
#[test]
fn submit_is_not_a_command() {
    assert_cmd::Command::cargo_bin("aoc").unwrap()
        .args(["submit", "1", "1", "42"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("unrecognized subcommand").or(predicates::str::contains("unexpected argument")));
}
```

- [ ] **Step 2: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test no_submit`.
Expected: FAIL — `submit` is still accepted and exits 0.

- [ ] **Step 3: Delete the machinery**

Remove the subcommand and its dispatch arm; delete `cmd/submit.rs`, `submit.rs` test, the six `answer_*.html` fixtures, `fetch::Client::submit` and `fetch_stub`'s submit test, `prompt::{Verdict, VerdictKind, parse_verdict, wait_text}` and their tests, `AppError::{Rejected, TooSoon}` and their constructors/exit-code arms, and the two `exit_code` assertions that mention them.

- [ ] **Step 4: Run the suite**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS, and `aoc --help` no longer lists `submit`.

- [ ] **Step 5: Commit**

```bash
git add -A cli && git commit -m "feat: remove answer submission and its verdict parsing"
```

---

### Task 2: `--ai` instead of `--no-ai`, and `--force`

**Files:**
- Modify: `cli/src/cli.rs`, `cli/src/cmd/new.rs`, `cli/src/render.rs`, `cli/tests/new.rs`, `cli/tests/scaffold.rs`

**Interfaces:**
- Produces: `Command::New { day, ai: bool, force: bool }` (flags `--ai`, `--force`); `render::Scaffold { created, skipped, replaced }`; `render::scaffold(root, ctx, force: bool) -> Result<Scaffold>`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/new.rs
#[test]
fn new_does_not_call_the_model_by_default() {
    let repo = repo_with_mise();
    // A third canned reply is waiting for the model; today the mentor takes it and
    // writes mentor.md, which is exactly what this test forbids.
    let (base, _rx) = stub_sequence(&[input_body(), page_body(), llm_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base.clone()).env("AOC_LLM_BASE_URL", base)
        .env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua").env("AOC_LLM_API_KEY", "k")
        .args(["new", "1"]).assert().success();
    assert!(!repo.path().join("inputs/2026/day01/mentor.md").exists());
}

#[test]
fn new_with_ai_writes_the_mentor_brief() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_body(), llm_body()]);
    aoc_cmd(repo.path())
        .env("AOC_BASE_URL", base.clone()).env("AOC_LLM_BASE_URL", base)
        .env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua").env("AOC_LLM_API_KEY", "k")
        .args(["new", "1", "--ai"]).assert().success();
    assert!(read(repo.path(), "inputs/2026/day01/mentor.md").contains("# Day 01 mentor"));
}

#[test]
fn force_rewrites_templates_but_not_inputs() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::write(repo.path().join("kotlin/src/main/kotlin/Day01.kt"), "// solved").unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/sample.txt"), "KEEP").unwrap();
    aoc_cmd(repo.path()).args(["new", "1", "--offline", "--force"]).assert().success()
        .stdout(predicates::str::contains("replaced").and(predicates::str::contains("Day01.kt")));
    assert!(!read(repo.path(), "kotlin/src/main/kotlin/Day01.kt").contains("// solved"));
    assert_eq!(read(repo.path(), "inputs/2026/day01/sample.txt"), "KEEP");
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml --test new`.
Expected: FAIL — `--ai`/`--force` are unknown flags; the mentor still fires by default.

- [ ] **Step 3: Implement**

`Command::New { day, ai, force }`; `cmd::new::run(cfg, day, ai, force)`. Mentor block gated on `!cfg.offline && ai`. `render::scaffold` gains `force`: with it, every template is rewritten and recorded in `replaced` (the old contents are not preserved); without it, existing files go to `skipped` as today. Print `N file(s) created, M replaced, K already there` and, for each replaced path, one line.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add -A cli && git commit -m "feat: opt-in mentor and a forced template rewrite"
```

---

### Task 3: Templates without the edge-case placeholder

**Files:**
- Modify: `cli/templates/Day.kt.tpl`, `cli/templates/DayTest.kt.tpl`, `cli/templates/day.py.tpl`, `cli/templates/test_day.py.tpl`, `cli/tests/scaffold.rs`

**Interfaces:**
- Produces: rendered test files containing exactly one test method/function plus a `// add a boundary case from the mentor brief` / `# add a boundary case from the mentor brief` comment.

- [ ] **Step 1: Write the failing test**

```rust
// cli/tests/scaffold.rs
#[test]
fn test_templates_ship_one_sample_test_only() {
    let repo = tempfile::tempdir().unwrap();
    render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }, false).unwrap();
    let py = std::fs::read_to_string(repo.path().join("python/test_day01.py")).unwrap();
    let kt = std::fs::read_to_string(repo.path().join("kotlin/src/test/kotlin/Day01Test.kt")).unwrap();
    assert_eq!(py.matches("def test_").count(), 1);
    assert_eq!(kt.matches("@Test").count(), 1);
    assert!(py.contains("# add a boundary case"));
    assert!(kt.contains("// add a boundary case"));
}
```

- [ ] **Step 2: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test scaffold`.
Expected: FAIL — two tests per language today.

- [ ] **Step 3: Edit the four templates**

Drop `test_part1_edge_case` / `part1EdgeCase` and the `Ignore` import; leave the boundary-case comment in their place. Do not touch `part1`/`part2` bodies.

- [ ] **Step 4: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: templates ship the sample test only"
```

---

### Task 4: `aoc review`

**Files:**
- Create: `cli/src/cmd/review.rs`, `cli/tests/review.rs`
- Modify: `cli/src/cli.rs`, `cli/src/main.rs`, `cli/src/cmd/mod.rs`, `cli/src/mentor.rs`, `cli/tests/fixtures/` (one review reply per language)

**Interfaces:**
- Produces: `Command::Review { day: Day }`; `mentor::review_request(model, lang, prompt_md, source) -> serde_json::Value`; `mentor::split_review(reply: &str) -> (String, Option<String>)`; `cmd::review::run(cfg, day) -> Result<()>`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/review.rs — with stub_llm(fixture)
#[test]
fn review_writes_a_separate_run_file_for_python() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::write(repo.path().join("python/day01.py"), "def part1(d):\n    return 1\n").unwrap();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    let (base, rx) = stub_llm(include_str!("fixtures/review_python.md"));
    aoc_cmd(repo.path()).env("AOC_LLM_API_KEY", "k").env("AOC_LLM_BASE_URL", base)
        .args(["review", "1"]).assert().success()
        .stdout(predicates::str::contains("lookup"));
    let out = read(repo.path(), "python/day01_review.py");
    assert!(out.contains("part1_optimised"));
    assert!(out.contains("__main__"));
    assert_eq!(read(repo.path(), "python/day01.py"), "def part1(d):\n    return 1\n");
    assert!(next_request(&rx).contains("def part1"));
}

#[test]
fn review_writes_a_kotlin_file_that_the_build_ignores() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "3", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day03")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day03/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = stub_llm(include_str!("fixtures/review_kotlin.md"));
    aoc_cmd(repo.path()).env("AOC_LLM_API_KEY", "k").env("AOC_LLM_BASE_URL", base)
        .args(["review", "3"]).assert().success();
    assert!(read(repo.path(), "kotlin/src/main/kotlin/Day03Review.kt").contains("part1Optimised"));
    assert!(!read(repo.path(), "kotlin/build.gradle.kts").contains("Day03Review"));
}

#[test]
fn a_reply_without_code_fails_without_writing() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = stub_llm("Prose only, no fenced block.");
    aoc_cmd(repo.path()).env("AOC_LLM_API_KEY", "k").env("AOC_LLM_BASE_URL", base)
        .args(["review", "1"]).assert().code(2);
    assert!(!repo.path().join("python/day01_review.py").exists());
}

#[test]
fn review_without_a_solution_names_the_new_command() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day01/prompt.md"), "PUZZLE").unwrap();
    aoc_cmd(repo.path()).env("AOC_LLM_API_KEY", "k").args(["review", "1"]).assert().code(1)
        .stderr(predicates::str::contains("aoc new 1"));
}
```

Also add unit tests in `cli/src/mentor.rs`:

```rust
#[test] fn split_review_keeps_prose_and_takes_the_last_block() {
    let (prose, code) = split_review("Lookup is O(n).\n\n```python\nfirst\n```\n\nand\n\n```python\nsecond\n```\n");
    assert!(prose.contains("Lookup is O(n)"));
    assert_eq!(code.unwrap().trim(), "second");
}
#[test] fn split_review_without_a_block_returns_no_code() {
    let (prose, code) = split_review("Prose only.");
    assert_eq!(prose.trim(), "Prose only.");
    assert!(code.is_none());
}
```

Fixtures: `review_python.md` = prose mentioning "lookup" then one ```` ```python ```` block with `part1_optimised`/`part2_optimised`; `review_kotlin.md` = prose then one ```` ```kotlin ```` block with `part1Optimised`/`part2Optimised` using fully-qualified JDK names.

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml --test review`.
Expected: FAIL — no `review` subcommand.

- [ ] **Step 3: Implement**

Clap variant `Review { day }`. `mentor::review_request`: system = `SKILL.md` + a review directive requiring the two optimised function names, no imports (fully-qualified JDK names for Kotlin), and exactly one fenced block; user = prompt plus the solution in a fenced block. Reuse the same transport as `ask` by extracting its POST into `fn post(cfg, body) -> Result<String>` and calling it from both. `split_review` returns the text outside the last fenced block and that block's body. `cmd::review::run` reads `prompt.md` (missing → `AppError::usage("no prompt.md … run \`aoc new N\` first")`), resolves the source path per language (missing → same style of message), calls the model, prints the prose, and on `None` code returns `AppError::network` **before** writing anything. On success it writes the target file: header line, blank line, code block body, blank line, then the generated `main`.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add -A cli && git commit -m "feat: aoc review writes an optimised side file"
```

---

### Task 5: Report the part status, and nudge after a passing test

**Files:**
- Modify: `cli/src/prompt.rs`, `cli/src/cmd/new.rs`, `cli/src/cmd/exec.rs`, `cli/tests/new.rs`, `cli/tests/exec_commands.rs`

**Interfaces:**
- Produces: `prompt::part_count(prompt_md: &str) -> usize` (1 or 2); `aoc new` prints `Part One only — AoC hasn't accepted Part 1 yet` or `Part Two unlocked — prompt.md updated`; `aoc test` prints, only on success and only when `prompt.md` exists with one part, `tests pass — if AoC accepted Part 1, run aoc new N for Part Two`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/src/prompt.rs
#[test] fn part_count_reads_the_heading_tags() {
    assert_eq!(part_count("## --- Day 1: X ---\n\ntext"), 1);
    assert_eq!(part_count("## --- Day 1: X ---\n\ntext\n\n## --- Part Two ---\n\nmore"), 2);
    assert_eq!(part_count(""), 1);
}

// cli/tests/new.rs
#[test]
fn new_reports_which_parts_the_page_offers() {
    let repo = repo_with_mise();
    let (base, _rx) = stub_sequence(&[input_body(), page_body()]);
    aoc_cmd(repo.path()).env("AOC_BASE_URL", base).env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua").args(["new", "1"]).assert().success()
        .stdout(predicates::str::contains("Part Two unlocked"));
}

// cli/tests/exec_commands.rs — add `use predicates::prelude::*;` for `.not()`
#[test]
fn passing_tests_nudge_towards_part_two() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "4", "--offline"]).assert().success();
    std::fs::create_dir_all(repo.path().join("inputs/2026/day04")).unwrap();
    std::fs::write(repo.path().join("inputs/2026/day04/prompt.md"), "## --- Day 4: X ---\n\ntext").unwrap();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["test", "4"]).assert().success()
        .stderr(predicates::str::contains("run aoc new 4"));
}

#[test]
fn a_day_with_no_prompt_gets_no_nudge() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "5", "--offline"]).assert().success();
    fake_program(repo.path(), "gradle", &repo.path().join("calls.log"));
    aoc_with_fake_path(repo.path(), repo.path()).args(["test", "5"]).assert().success()
        .stderr(predicates::str::contains("aoc new").not());
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: FAIL — neither message exists.

- [ ] **Step 3: Implement**

`part_count` counts `--- Part Two ---` (and `--- Part Three ---`… by the same rule) in the Markdown, returning 1 when absent. `new` computes it from the freshly fetched page's article list (`to_markdown_parts(&html).len()`) and prints the line after the file summary. `exec::test` prints the nudge to stderr when the child exits 0 and `prompt::part_count` of `prompt.md` is 1; a missing `prompt.md` prints nothing.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add -A cli && git commit -m "feat: report unlocked parts and nudge after a green day"
```

---

### Task 6: Docs and the skill's review rule

**Files:**
- Modify: `README.md`, `SKILL.md`
- Delete: nothing

**Interfaces:**
- Produces: a README whose flow has no `submit`, and a `SKILL.md` whose review mode is allowed to emit one optimised implementation.

- [ ] **Step 1: Update `SKILL.md`**

In **Review mode**, state that the command that calls it is post-solve and that it may therefore emit a complete optimised implementation: the two functions named by the caller, no imports (fully-qualified JDK names for Kotlin), one fenced block, with the prose outside the block naming the tradeoffs (complexity before/after, memory, readability). Keep the briefing sections hint-only.

- [ ] **Step 2: Update the README flow**

```bash
aoc new 1                     # files, input, prompt, sample — no model call
aoc test 1                    # red, then green as you write part1
# paste the Part 1 answer into the browser
aoc new 1                     # says "Part Two unlocked", prompt.md now has both
aoc mentor 1                  # only when stuck: hints, traps, edge cases
aoc review 1                  # after solving: prose on stdout, optimised code in
                              # python/day01_review.py or kotlin/.../Day01Review.kt
```

Add `--ai` and `--force` to the flags table and drop `aoc submit`.

- [ ] **Step 3: Verify by hand**

Run: `mise run build-cli && mise run test-cli`, then in the repo: `aoc new 1 --offline --force` (expect the replaced list), `aoc test 1 --lang py` (expect the nudge), `aoc review 1` (expect exit 1 naming `aoc new 1` when no solution exists, or a written file when one does).

- [ ] **Step 4: Commit**

```bash
git add README.md SKILL.md && git commit -m "docs: the solve-first loop, and review allowed to rewrite"
```
