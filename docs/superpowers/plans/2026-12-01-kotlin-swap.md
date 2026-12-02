# Kotlin Swap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Haskell side of the `aoc` harness with Kotlin on Gradle, keeping every other behaviour identical.

**Architecture:** `cabal.rs` becomes `gradle.rs` with the same shape (discover days from the source tree → generate the build file wholesale → write it). `Lang::Hs` becomes `Lang::Kt`, `haskell/` becomes `kotlin/`, and the three Haskell templates become two Kotlin ones (`Utils.kt` is hand-written, not templated).

**Tech Stack:** Rust `aoc` CLI (unchanged), mise-pinned `java` 21, `gradle` 9.9, `kotlin` 2.4 (REPL), JUnit 5 through `kotlin("test")`.

**Spec:** `docs/superpowers/specs/2026-12-01-aoc-harness-design.md` (see the Amendment section)

## Global Constraints

- `[tools]`: `rust = "stable"`, `python = "3.13"`, `java = "temurin-21"`, `gradle = "9.9"`, `kotlin = "2.4.21"`. `[settings] auto_install = false` stays. `AOC_LANG = "kt"`.
- `--lang kt|py`; precedence `--lang` > `AOC_LANG` > `kt`.
- Paths: `kotlin/build.gradle.kts`, `kotlin/settings.gradle.kts`, `kotlin/src/main/kotlin/Day<dd>.kt`, `kotlin/src/main/kotlin/Utils.kt`, `kotlin/src/test/kotlin/Day<dd>Test.kt`.
- Command table: run = `gradle -q runDay<dd>`; test = `gradle test --tests Day<dd>Test`; repl = `gradle compileKotlin` then `kotlinc -i -cp build/classes/kotlin/main`; all with cwd `kotlin/`.
- Generated Gradle content: Kotlin JVM plugin `2.4.21`, `mavenCentral()`, `kotlin("test")`, `jvmToolchain(21)`, one `JavaExec` task per day with `mainClass = "Day<dd>Kt"`.
- Exit codes unchanged: 0 ok · 1 usage/IO · 2 network/auth · 3 child not spawned · 4 rejected · 5 too soon · child failures propagate.
- `inputs/`, `.env`, `cli/target/`, `kotlin/.gradle/`, `kotlin/build/`, `python/.venv/` are gitignored.
- No test may touch the network, a real session cookie, or a real `gradle`/`kotlinc`/`python`.
- Everything Haskell is deleted, not left dormant: `haskell/`, `cli/src/cabal.rs`, `cli/tests/cabal.rs`, the `Solution.hs.tpl`/`DaySpec.hs.tpl`/`Day.hs.tpl` templates, `kotlin`'s counterpart `Utils.hs`, and the `### Haskell` section of `SKILL.md`.

## Review Focus

- `aoc new` on a repo that still has a `haskell/` tree from before the swap: must scaffold Kotlin and never resurrect Haskell.
- `aoc run` for a day whose `Day<dd>.kt` was never created: Gradle must not be invoked on a nonexistent task name.
- A day file with a non-day name (`DayUtils.kt`, `Day1.kt`): discover must skip it, not emit `runDayUti`/duplicate stanzas.
- `aoc repl 1` before any build: the compile step runs first, and a compile failure surfaces the compiler output and its exit code.
- Unused `kotlin/` directory on a fresh clone (only `Utils.kt`): generation must still emit a valid `build.gradle.kts` with no day tasks.

---

### Task 1: Kotlin toolchain in mise

**Files:**
- Modify: `mise.toml`, `.gitignore`

**Interfaces:**
- Produces: `gradle --version`, `kotlin -version` and `java -version` available in-repo; `AOC_LANG = "kt"`; `kotlin/.gradle/` and `kotlin/build/` ignored.

- [ ] **Step 1: Edit `mise.toml`**

Replace the `ghc`/`cabal` lines with `java = "temurin-21"`, `gradle = "9.9"`, `kotlin = "2.4.21"`, and set `AOC_LANG = "kt"`. Add `kotlin/.gradle/` and `kotlin/build/` to `.gitignore`.

- [ ] **Step 2: Install and verify**

Run: `mise install java gradle kotlin && mise exec -- gradle --version && mise exec -- kotlin -version`.
Expected: Gradle 9.9.x with a JVM 21 line, and a Kotlin 2.4.21 banner. Record the JVM line; if Gradle picks a different JDK, pin `JAVA_HOME` via `[env]` in `mise.toml`.

- [ ] **Step 3: Commit**

```bash
git add mise.toml .gitignore && git commit -m "chore: pin java, gradle and kotlin in mise"
```

---

### Task 2: `Lang::Kt`, `kt_dir`, default language

**Files:**
- Modify: `cli/src/cli.rs`, `cli/src/config.rs`, `cli/src/runner.rs`, `cli/src/main.rs`, `cli/src/cmd/exec.rs`, `cli/src/cmd/mentor.rs`, `cli/src/cmd/new.rs`, `cli/tests/config.rs`, `cli/tests/runner.rs`

**Interfaces:**
- Produces: `Lang::Kt` (parses `kt`, prints `kt`), `Config::kt_dir() -> PathBuf` = `<root>/kotlin`, `resolve_lang` default `Lang::Kt`, and the Kotlin rows of the runner table (`gradle -q runDay<dd>`, `gradle test --tests Day<dd>Test`).

- [ ] **Step 1: Update the tests first**

In `cli/src/cli.rs` tests: `assert_eq!("kt".parse::<Lang>().unwrap().to_string(), "kt")`, `assert!("hs".parse::<Lang>().is_err())`.
In `cli/src/config.rs` tests: `assert_eq!(resolve_lang(None, &|_: &str| None), Lang::Kt)`, `assert_eq!(resolve_lang(None, &|_: &str| Some("kt".into())), Lang::Kt)`.
In `cli/tests/config.rs`: `assert_eq!(cfg.kt_dir(), repo.path().join("kotlin"));`
In `cli/tests/runner.rs`, retarget the existing table test to `Lang::Kt` with the argv above, so the crate still compiles as a whole.

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: FAIL — `Kt` does not exist, `kt_dir` does not exist.

- [ ] **Step 3: Implement**

Rename the variant `Hs` → `Kt` everywhere it is matched, parse `"kt"` → `Kt` and reject `"hs"`, change the default in `resolve_lang` to `Lang::Kt`, rename `hs_dir` → `kt_dir` (path `kotlin`), and rewrite the runner's Kotlin rows: run = `["-q", "runDay<dd>"]`, test = `["test", "--tests", "Day<dd>Test"]`, repl = `["compileKotlin"]` (Task 5 adds the second repl invocation).

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS for the whole suite; the command-level tests still scaffold Haskell paths and fail at runtime, which Task 3 fixes.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: kotlin as the compiled language variant"
```

---

### Task 3: Kotlin templates, `Utils.kt`, scaffolding

**Files:**
- Create: `cli/templates/Day.kt.tpl`, `cli/templates/DayTest.kt.tpl`, `kotlin/src/main/kotlin/Utils.kt`
- Delete: `cli/templates/Solution.hs.tpl`, `cli/templates/DaySpec.hs.tpl`, `cli/templates/Day.hs.tpl`
- Modify: `cli/src/render.rs`, `cli/tests/scaffold.rs`

**Interfaces:**
- Produces: `render::scaffold(root, ctx)` writing four files: `kotlin/src/main/kotlin/Day<dd>.kt`, `kotlin/src/test/kotlin/Day<dd>Test.kt`, `python/day<dd>.py`, `python/test_day<dd>.py`.

- [ ] **Step 1: Update the tests first**

`cli/tests/scaffold.rs`: assert `created.len() == 4`, that the two Kotlin paths exist, that no `haskell/` path exists after scaffolding, and that `skipped.len() == 4` on the second run.

- [ ] **Step 2: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test scaffold`.
Expected: FAIL — `created.len()` is 5 and the Kotlin files are missing.

- [ ] **Step 3: Write the templates and `Utils.kt`**

`Day.kt.tpl`: `package {{YEAR}}` is **not** used — keep it package-free; a `parse(input: String): List<String>`, `fun part1(input: String): Any = TODO("part 1")`, `fun part2(...)`, and `fun main()` printing both from `Utils.input({{YEAR}}, {{DAY}})`. `DayTest.kt.tpl`: `kotlin.test` asserts on `part1(Utils.sample(...))`, skipping when the sample is blank (JUnit 5 `Assumptions.assumeFalse`), plus one `@Disabled`-style placeholder edge-case test. `Utils.kt`: `object Utils { fun repoRoot(): Path, fun dayFile(year: Int, day: Int, name: String): Path, fun input(year: Int, day: Int): String, fun sample(year: Int, day: Int): String }`, walking up to `mise.toml`.

- [ ] **Step 4: Point `render::scaffold` at the new table**

Four entries, Kotlin first. Delete the three Haskell template files.

- [ ] **Step 5: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test scaffold`.
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add cli kotlin && git commit -m "feat: kotlin day templates, utils and scaffolding"
```

---

### Task 4: `gradle.rs` replaces `cabal.rs`

**Files:**
- Create: `cli/src/gradle.rs`, `cli/tests/gradle.rs`
- Delete: `cli/src/cabal.rs`, `cli/tests/cabal.rs`
- Modify: `cli/src/lib.rs`, `cli/src/cmd/new.rs`, `cli/src/cmd/sync.rs` (call sites only)

**Interfaces:**
- Produces: `gradle::DayEntry { day: Day }`, `gradle::discover(kt_dir: &Path) -> Result<Vec<DayEntry>>`, `gradle::generate(&[DayEntry]) -> String`, `gradle::settings() -> &'static str`, `gradle::write(kt_dir: &Path, &[DayEntry]) -> Result<Vec<PathBuf>>`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/gradle.rs
#[test] fn generate_emits_one_task_per_day_in_order() {
    let out = gradle::generate(&[DayEntry { day: Day::new(2) }, DayEntry { day: Day::new(1) }]);
    assert!(out.starts_with("// generated by `aoc`"));
    assert!(out.contains("kotlin(\"jvm\") version \"2.4.21\""));
    assert!(out.contains("jvmToolchain(21)"));
    assert!(out.contains("testImplementation(kotlin(\"test\"))"));
    assert!(out.contains("tasks.register<JavaExec>(\"runDay01\")"));
    assert!(out.contains("mainClass.set(\"Day01Kt\")"));
    assert!(out.find("runDay01").unwrap() < out.find("runDay02").unwrap());
}
#[test] fn no_days_still_generates_a_valid_build() {
    let out = gradle::generate(&[]);
    assert!(out.contains("plugins") && !out.contains("tasks.register"));
}
#[test] fn discover_accepts_only_day_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src/main/kotlin")).unwrap();
    for name in ["Day01.kt", "Day25.kt", "DayUtils.kt", "Day1.kt", "Main.kt"] {
        std::fs::write(dir.path().join("src/main/kotlin").join(name), "").unwrap();
    }
    let days = gradle::discover(dir.path()).unwrap();
    assert_eq!(days.iter().map(|d| d.day.n()).collect::<Vec<_>>(), vec![1, 25]);
}
#[test] fn write_creates_both_files() {
    let dir = tempfile::tempdir().unwrap();
    let paths = gradle::write(dir.path(), &[]).unwrap();
    assert_eq!(paths.len(), 2);
    assert!(dir.path().join("settings.gradle.kts").exists());
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml --test gradle`.
Expected: FAIL to compile — no `gradle` module.

- [ ] **Step 3: Implement**

`discover` reads `<kt_dir>/src/main/kotlin`, keeps names matching `Day` + 1–2 digits + `.kt` whose digits parse to `Day` (so `Day1.kt` and `DayUtils.kt` are skipped), sorted. `generate` emits the header comment, `plugins { kotlin("jvm") version "2.4.21" }`, `repositories { mavenCentral() }`, `dependencies { testImplementation(kotlin("test")) }`, `kotlin { jvmToolchain(21) }`, then per day a `JavaExec` registration. `settings()` emits `rootProject.name = "aoc-kotlin"`. `write` writes both files and returns their paths. Delete `cabal.rs`, `cabal` test, and update the two call sites to the new names.

- [ ] **Step 4: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test gradle && cargo build --manifest-path cli/Cargo.toml`.
Expected: PASS and a clean build (no `cabal::` references left).

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: generated gradle build file replaces the cabal file"
```

---

### Task 5: REPL sequencing and command-level tests

**Files:**
- Modify: `cli/src/runner.rs`, `cli/src/cmd/exec.rs`, `cli/tests/runner.rs`, `cli/tests/exec_commands.rs`

**Interfaces:**
- Consumes: `runner::invocation` from Task 2.
- Produces: `runner::repl_invocations(lang, kt_dir, py_dir, day) -> Vec<Invocation>` returning `[gradle compileKotlin, kotlinc -i -cp build/classes/kotlin/main]` for Kotlin and `[python -i day<dd>.py]` for Python; `cmd::exec::repl` runs them in order and stops at the first failure.

- [ ] **Step 1: Update the tests first**

```rust
// cli/tests/runner.rs
#[test] fn kotlin_repl_compiles_before_the_kotlinc_repl() {
    let kt = std::path::PathBuf::from("/repo/kotlin");
    let py = std::path::PathBuf::from("/repo/python");
    let invocations = runner::repl_invocations(Lang::Kt, &kt, &py, Day::new(1));
    assert_eq!(invocations.len(), 2);
    assert_eq!((invocations[0].program.as_str(), invocations[0].args.clone()), ("gradle", vec!["compileKotlin".to_string()]));
    assert_eq!(invocations[1].program, "kotlinc");
    assert!(invocations[1].args.iter().any(|a| a.ends_with("build/classes/kotlin/main")));
    assert_eq!(runner::repl_invocations(Lang::Py, &kt, &py, Day::new(1)).len(), 1);
}

// cli/tests/exec_commands.rs
#[test] fn run_uses_the_kotlin_dir_and_gradle_argv() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["run", "1"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "gradle -q runDay01\nkotlin\n");
}
#[test] fn repl_compiles_then_opens_kotlinc() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    let log = repo.path().join("calls.log");
    fake_program(repo.path(), "gradle", &log);
    fake_program(repo.path(), "kotlinc", &log);
    aoc_with_fake_path(repo.path(), repo.path()).args(["repl", "1"]).assert().success();
    assert_eq!(read(repo.path(), "calls.log"), "gradle compileKotlin\nkotlin\nkotlinc -i -cp build/classes/kotlin/main\nkotlin\n");
}
#[test] fn a_compile_failure_stops_the_repl_and_keeps_its_code() {
    let repo = repo_with_mise();
    aoc_cmd(repo.path()).args(["new", "1", "--offline"]).assert().success();
    fake_program_exiting(repo.path(), "gradle", 2);
    aoc_with_fake_path(repo.path(), repo.path()).args(["repl", "1"]).assert().code(2);
}
```

- [ ] **Step 2: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test runner`.
Expected: FAIL — `repl_invocations` does not exist and the Kotlin rows do not exist.

- [ ] **Step 3: Implement**

Add `repl_invocations` and point `cmd/exec.rs::repl` at it, running each invocation in order and returning `AppError::child(code)` at the first nonzero exit. Replace the Haskell argv expectations in the existing command-level tests with the Kotlin ones.

- [ ] **Step 4: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test runner`.
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: kotlin run, test and repl invocations"
```

---

### Task 6: Wire `new`, `sync`, `run`/`test`/`repl` to Kotlin

**Files:**
- Modify: `cli/src/cmd/new.rs`, `cli/src/cmd/sync.rs`, `cli/src/cmd/exec.rs`, `cli/src/cmd/mentor.rs`, `cli/tests/new.rs`, `cli/tests/sync_mentor.rs`, `cli/tests/end_to_end.rs`

**Interfaces:**
- Consumes: `render::scaffold`, `gradle::{discover, write}`, `runner::{invocation, repl_invocations}`.
- Produces: the same command behaviour as the spec, with `kotlin/` in place of `haskell/`.

- [ ] **Step 1: Update the tests first**

In `new.rs`: Kotlin paths, `4 file(s) created`, a `haskell/` path asserted absent after `new` (Review Focus 1). In `sync_mentor.rs`: assert `build.gradle.kts` contains `runDay01`, and after deleting `src/main/kotlin/Day01.kt` it does not. In `end_to_end.rs`: the whole flow from a nested `python/` directory against `kotlin/`.
Add one test for Review Focus 2 (the guard lands in this task): `aoc run 9` in a repo with no `Day09.kt` exits 1 with a message naming `aoc new 9`, and no `gradle` is spawned.

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: FAIL — Haskell paths and `cabal` argv.

- [ ] **Step 3: Implement**

`cmd::exec::{run,test}` check `<kt_dir>/src/main/kotlin/Day<dd>.kt` (or `<py_dir>/day<dd>.py` for Python) exists first and return `AppError::usage("no Day<dd>.kt — run `aoc new <dd>` first")`; `repl` does the same. Swap `cabal::` for `gradle::` and `hs_dir()` for `kt_dir()` in `new`, `sync`, `mentor`.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`.
Expected: PASS, whole suite green.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: all commands target the kotlin tree"
```

---

### Task 7: Delete Haskell, update docs and the mentor skill

**Files:**
- Delete: `haskell/` (whole tree)
- Modify: `SKILL.md`, `README.md`, `docs/superpowers/specs/2026-12-01-aoc-harness-design.md` (status line only), `.gitignore`

**Interfaces:**
- Produces: no Haskell anywhere; `### Kotlin` in the skill's per-language section.

- [ ] **Step 1: Delete the tree**

Run: `git rm -r haskell`.

- [ ] **Step 2: Replace the skill's Haskell section**

In `SKILL.md`, replace `### Haskell` with `### Kotlin`: stdlib-first (`readLines`, `split`, `Regex`, `IntArray`/`LongArray`, `ArrayDeque`, `java.util.PriorityQueue`, `HashMap`/`HashSet`, `generateSequence`), `data class` for parsed records, sequence vs list laziness, `Long` when values can exceed `Int`, JVM boxing traps (`Array<Int>` vs `IntArray`, `MutableMap.getOrPut`), hazards (mutable shared state, `!!`, `subList` views aliasing, `StringBuilder` for concatenation loops), style (small top-level `parse`/`part1`/`part2`, no globals), tests via `kotlin.test` on `Utils.sample`.

- [ ] **Step 3: Update the README**

Replace the Haskell layout block with `kotlin/src/main/kotlin/Day<dd>.kt`, `kotlin/src/test/kotlin/Day<dd>Test.kt`, `kotlin/build.gradle.kts` (generated), and the Kotlin commands (`aoc run 1` → `gradle -q runDay01`). Note that the first run downloads the Kotlin plugin.

- [ ] **Step 4: Verify end to end**

Run: `mise run build-cli && mise run test-cli`, then from `python/`: `aoc new 1 --offline` and `aoc sync`; confirm `kotlin/build.gradle.kts` contains `runDay01` and `git status` shows no `haskell/`, no `kotlin/build/`, no `kotlin/.gradle/`.
Then, once (needs network for the Maven download): `cd kotlin && gradle -q runDay01`, expecting the scaffolded `part 1: TODO` output or a `TODO("part 1")` exception, which proves the generated build file is valid.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat: replace haskell with kotlin across the harness"
```
