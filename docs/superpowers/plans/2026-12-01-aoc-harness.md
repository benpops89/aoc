# AoC Harness Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Rust `aoc` binary that scaffolds an Advent of Code day in Haskell and Python, fetches input and puzzle text, briefs an LLM mentor, runs/tests/repls the day, and submits answers.

**Architecture:** One crate at `cli/`, split by responsibility: `cli` (clap surface), `config` (repo root, `.env`, language/year resolution), `render` (embedded templates), `cabal` (deterministic `.cabal` generation), `prompt` (HTML→Markdown, verdict parsing), `fetch` (AoC HTTP), `mentor` (opencode-go HTTP), `runner` (child processes), `cmd/*` (one file per subcommand). Every command resolves paths from the repo root, so it works from any subdirectory.

**Tech Stack:** Rust stable (mise), `clap` 4 derive, `chrono`, `ureq` 3, `scraper`, `htmd`, `serde_json`, `anyhow`; dev: `assert_cmd`, `predicates`, `tempfile`. Tests use `std::net::TcpListener` stubs — no network, no GHC.

**Spec:** `docs/superpowers/specs/2026-12-01-aoc-harness-design.md`

## Global Constraints

- Toolchains pinned in `mise.toml`: `rust = "stable"`, `python = "3.13"`, `ghc = "9.10"`, `cabal = "3.12"`. Only Rust is installed during this plan.
- `_.path = ["cli/target/release"]`, `_.file = ".env"`, `AOC_LANG` default `hs`, `AOC_USER_AGENT` required, `AOC_LLM_MODEL` default `deepseek-v4.1-flash`, LLM base `https://opencode.ai/inference/go/openai/v1`, AoC base `https://adventofcode.com` (overridable via `AOC_BASE_URL` for tests).
- Exit codes: 0 ok · 1 usage/local I/O · 2 network or AoC auth · 3 child not spawned · 4 answer rejected · 5 submitted too soon. A child that ran and failed propagates its own code.
- Days are 1–25, accepted as `1` or `01`; directories and template placeholders use zero-padded `dd`, templates also get unpadded `day` and 4-digit `year`.
- Language precedence: `--lang` > `AOC_LANG` > `hs`. Years: `--year` > current local year.
- `inputs/`, `.env`, `cli/target/`, `python/.venv/` are gitignored. `haskell/aoc-haskell.cabal` is generated: never hand-edited.
- Generated Cabal content: `GHC2021`, `-O2 -Wall`, library `aoc-haskell` exposing `Utils` and `Day<dd>.Solution`, one `executable day<dd>`, one `test-suite day<dd>`.
- Submissions are never retried. Answers are trimmed of surrounding whitespace before POSTing.
- No test may touch the network, a real session cookie, or a real `cabal`/`python`.

## Review Focus

- `aoc` invoked from a nested subdirectory, or outside any repo: root must be found, and outside must be one clear message, never a panic or empty file.
- Answer ` 1234 ` pasted by a human: trimmed, posted as `1234`, never `1234 ` (AoC compares exactly).
- Day 25 has no Part 2: a correct Part 1 must still succeed with no second article in the response.
- Missing or expired session cookie: actionable message naming `AOC_SESSION`, no zero-byte `input.txt` left behind.
- Zero-byte or whitespace-only `input.txt`/`sample.txt`: treated as missing (`input.txt` refetched, sample refilled), not as valid content.

---

### Task 1: Crate, mise, and a buildable binary

**Files:**
- Create: `mise.toml`, `.gitignore`, `.env.example`, `cli/Cargo.toml`, `cli/src/main.rs`, `cli/tests/smoke.rs`

**Interfaces:**
- Produces: a `aoc` binary that answers `--version`/`--help`; `mise run build-cli` and `mise run test-cli` work.

- [ ] **Step 1: Install Rust and write `mise.toml`**

```toml
[tools]
rust = "stable"
python = "3.13"
ghc = "9.10"
cabal = "3.12"

[env]
_.file = ".env"
_.path = ["cli/target/release"]
AOC_LANG = "hs"
AOC_USER_AGENT = "github.com/ben/aoc (advent of code runner)"
AOC_LLM_MODEL = "deepseek-v4.1-flash"
AOC_LLM_BASE_URL = "https://opencode.ai/inference/go/openai/v1"
_.python.venv = { path = "python/.venv", create = true }

[tasks.build-cli]
run = "cargo build --release --manifest-path cli/Cargo.toml"

[tasks.test-cli]
run = "cargo test --manifest-path cli/Cargo.toml"
```

Run: `mise install` then `cargo --version`. Expected: a version line, `rustc`/`cargo` on PATH via mise shims.

- [ ] **Step 2: Write `.gitignore` and `.env.example`**

`.gitignore`: `inputs/`, `.env`, `cli/target/`, `python/.venv/`, `__pycache__/`, `*.hi`, `*.o`, `dist-newstyle/`, `result`.
`.env.example`: `AOC_SESSION=`, `AOC_LLM_API_KEY=`, each with a one-line comment saying where it comes from.

- [ ] **Step 3: Create the crate**

`cli/Cargo.toml` with `name = "aoc"`, `edition = "2024"`, and dependencies: `clap = { version = "4", features = ["derive"] }`, `chrono = "0.4"`, `ureq = { version = "3", features = ["json"] }`, `scraper = "0.21"`, `htmd = "0.1"`, `serde_json = "1"`, `anyhow = "1"`; dev-dependencies: `assert_cmd = "2"`, `predicates = "3"`, `tempfile = "3"`.

`cli/src/main.rs`: a `clap` `Parser` named `Cli` with `#[command(name = "aoc", version, about)]`, no subcommands yet, and `fn main() -> std::process::ExitCode` that prints nothing and returns `ExitCode::SUCCESS`.

- [ ] **Step 4: Write the failing test**

```rust
// cli/tests/smoke.rs
#[test]
fn version_and_help_run() {
    assert_cmd::Command::cargo_bin("aoc").unwrap().arg("--version").assert().success()
        .stdout(predicates::str::contains("aoc"));
    assert_cmd::Command::cargo_bin("aoc").unwrap().arg("--help").assert().success()
        .stdout(predicates::str::contains("Usage"));
}
```

- [ ] **Step 5: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL, because `Cli` has no `--version` yet.

- [ ] **Step 6: Add `version` to the parser and make it pass**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS. Then `mise run build-cli && aoc --version`.

- [ ] **Step 7: Commit**

```bash
git add mise.toml .gitignore .env.example cli docs
git commit -m "chore: rust crate, mise toolchain, design docs"
```

---

### Task 2: Day, Part, Lang, errors, `.env`, language precedence

**Files:**
- Create: `cli/src/cli.rs`, `cli/src/error.rs`, `cli/src/config.rs`

**Interfaces:**
- Produces `cli::Day` (`FromStr`, `Display` = `01`, `Day::new(u8) -> Day`, `n() -> u8`, `dd() -> String`), `cli::Part` (`FromStr` accepting `1`/`2`, `level() -> &'static str`), `cli::Lang` (`FromStr` accepting `hs`/`py`, `Display`), `error::AppError` with `exit_code() -> u8`, `config::resolve_lang(Option<Lang>, &dyn Fn(&str) -> Option<String>) -> Lang`, `config::parse_dotenv(&str) -> Vec<(String, String)>`.

- [ ] **Step 1: Write the failing tests**

```rust
// in cli/src/cli.rs
#[test] fn day_accepts_bare_and_padded() { assert_eq!("1".parse::<Day>().unwrap().dd(), "01"); assert_eq!("01".parse::<Day>().unwrap().n(), 1); assert_eq!("25".parse::<Day>().unwrap().n(), 25); }
#[test] fn day_rejects_out_of_range_and_junk() { assert!("0".parse::<Day>().is_err()); assert!("26".parse::<Day>().is_err()); assert!("01x".parse::<Day>().is_err()); }
#[test] fn part_and_lang_parse() { assert_eq!("2".parse::<Part>().unwrap().level(), "2"); assert_eq!("py".parse::<Lang>().unwrap().to_string(), "py"); assert!("rs".parse::<Lang>().is_err()); assert!("3".parse::<Part>().is_err()); }

// in cli/src/error.rs
#[test] fn every_error_has_an_exit_code() { assert_eq!(AppError::usage("x").exit_code(), 1); assert_eq!(AppError::network("x").exit_code(), 2); assert_eq!(AppError::spawn("x").exit_code(), 3); assert_eq!(AppError::rejected("x").exit_code(), 4); assert_eq!(AppError::too_soon("x").exit_code(), 5); }

// in cli/src/config.rs
#[test] fn language_precedence_is_flag_then_env_then_default() {
    let env = |k: &str| (k == "AOC_LANG").then(|| "py".to_string());
    assert_eq!(resolve_lang(Some(Lang::Hs), &env), Lang::Hs);
    assert_eq!(resolve_lang(None, &env), Lang::Py);
    assert_eq!(resolve_lang(None, &|_: &str| None), Lang::Hs);
    assert_eq!(resolve_lang(None, &|_: &str| Some("garbage".into())), Lang::Hs);
}
#[test] fn dotenv_parsing_covers_quotes_comments_and_blanks() {
    let parsed = parse_dotenv("# c\n\nA=1\nexport B=\"two words\"\nC='three'\nD=\n");
    assert_eq!(parsed, vec![("A".into(), "1".into()), ("B".into(), "two words".into()), ("C".into(), "three".into()), ("D".into(), "".into())]);
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile — the types do not exist.

- [ ] **Step 3: Implement the three modules**

`Day(u8)`, `Part`, `Lang` as small enums/structs with the stated `FromStr`/`Display`; `AppError` as an enum `{ Usage(String), Io(String, std::io::Error), Network(String), Spawn(String), Rejected(String), TooSoon(String) }` with constructors and `exit_code`; `parse_dotenv` splitting on the first `=`, stripping `export `, unquoting `"`/`'`, skipping `#` lines and blanks; `resolve_lang` falling through flag → `AOC_LANG` (ignoring unparsable values) → `Lang::Hs`. Declare `mod cli; mod error; mod config;` in `main.rs`.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli/src && git commit -m "feat: day/part/lang types, exit codes, dotenv and language precedence"
```

---

### Task 3: Command surface, repo root discovery, `Config`

**Files:**
- Modify: `cli/src/cli.rs` (clap structs), `cli/src/config.rs`, `cli/src/main.rs`
- Create: `cli/tests/config.rs`

**Interfaces:**
- Produces: `cli::Cli { global: Global, command: Command }`, `Global { lang: Option<Lang>, year: Option<i32>, offline: bool }` (`-l/--lang`, `-y/--year`, `--offline`, all `global = true`), `Command::{ New{day,no_ai}, Run{day}, Test{day}, Repl{day}, Submit{day,part,answer}, Mentor{day,review}, Sync }`, `config::find_root(&Path) -> Result<PathBuf>`, `config::Config { root, year, lang, offline, session, user_agent, aoc_base, llm: Llm { api_key, base_url, model } }`, `Config::resolve(&Global, &Path, &dyn Fn(&str) -> Option<String>) -> Result<Config>`, `Config::{input_dir(Day) -> PathBuf, hs_dir() -> PathBuf, py_dir() -> PathBuf, prompt_md(Day), sample_txt(Day), input_txt(Day), mentor_md(Day)}`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/config.rs
#[test] fn finds_root_from_nested_dir() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("mise.toml"), "").unwrap();
    std::fs::create_dir_all(repo.path().join("python/x")).unwrap();
    assert_eq!(config::find_root(&repo.path().join("python/x")).unwrap(), repo.path());
}
#[test] fn errors_outside_repo() {
    let dir = tempfile::tempdir().unwrap();
    let err = config::find_root(dir.path()).unwrap_err();
    assert!(err.to_string().contains("mise.toml"));
    assert_eq!(err.exit_code(), 1);
}
#[test] fn config_paths_for_day() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("mise.toml"), "").unwrap();
    let global = Global { lang: None, year: Some(2026), offline: true };
    let cfg = config::Config::resolve(&global, repo.path(), &|_: &str| None).unwrap();
    assert_eq!(cfg.input_txt(Day::new(1)), repo.path().join("inputs/2026/day01/input.txt"));
    assert_eq!(cfg.input_dir(Day::new(7)), repo.path().join("inputs/2026/day07"));
    assert_eq!(cfg.hs_dir(), repo.path().join("haskell"));
    assert_eq!(cfg.py_dir(), repo.path().join("python"));
}
#[test] fn cli_rejects_day_26_and_accepts_global_flags_after_subcommand() {
    Cli::try_parse_from(["aoc", "run", "26"]).unwrap_err();
    let cli = Cli::try_parse_from(["aoc", "run", "1", "--lang", "py", "-y", "2025"]).unwrap();
    assert_eq!(cli.global.lang, Some(Lang::Py));
    assert_eq!(cli.global.year, Some(2025));
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 3: Implement the surface and `Config`**

Clap derive structs as declared above; `Command` needs `#[command(subcommand)]`. `find_root` walks `start` and its ancestors for `mise.toml`. `Config::resolve` finds the root, reads `<root>/.env` via `parse_dotenv` only for keys the environment does not already define, resolves year (`global.year` else `chrono::Local::now().year()`), lang (`resolve_lang`), `session` from `AOC_SESSION`, `user_agent` from `AOC_USER_AGENT` (missing → `AppError::usage` naming the variable), `aoc_base` from `AOC_BASE_URL` (default `https://adventofcode.com`), and `llm` from `AOC_LLM_API_KEY` / `AOC_LLM_BASE_URL` / `AOC_LLM_MODEL`. `main.rs` matches the command and returns `Ok(())` for each, printing nothing yet.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS, and `aoc --help` lists `new run test repl submit mentor sync`.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: command surface, repo root discovery and config resolution"
```

---

### Task 4: Templates, placeholder substitution, scaffolding, hand-written loaders

**Files:**
- Create: `cli/templates/Solution.hs.tpl`, `cli/templates/DaySpec.hs.tpl`, `cli/templates/Day.hs.tpl`, `cli/templates/day.py.tpl`, `cli/templates/test_day.py.tpl`, `cli/src/render.rs`, `haskell/src/Utils.hs`, `python/utils.py`, `python/pyproject.toml`, `cli/tests/scaffold.rs`

**Interfaces:**
- Produces: `render::Ctx { year: i32, day: Day }`, `render::substitute(&str, &Ctx) -> String`, `render::Scaffold { created: Vec<PathBuf>, skipped: Vec<PathBuf> }`, `render::scaffold(root: &Path, ctx: &Ctx) -> Result<Scaffold>`.

- [ ] **Step 1: Write the failing tests**

```rust
// in cli/src/render.rs
#[test] fn substitutes_three_placeholders() { assert_eq!(substitute("{{YEAR}}/{{DD}}/{{DAY}}", &Ctx { year: 2026, day: Day::new(3) }), "2026/03/3"); }
#[test] fn leaves_unknown_placeholders_alone() { assert_eq!(substitute("{{NOPE}}", &Ctx { year: 2026, day: Day::new(1) }), "{{NOPE}}"); }

// cli/tests/scaffold.rs
#[test] fn scaffold_creates_five_files() {
    let repo = tempfile::tempdir().unwrap();
    let s = render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }).unwrap();
    assert_eq!(s.created.len(), 5);
    assert!(repo.path().join("haskell/src/Day01/Solution.hs").exists());
    assert!(repo.path().join("haskell/test/Day01Spec.hs").exists());
    assert!(repo.path().join("haskell/app/Day01.hs").exists());
    assert!(repo.path().join("python/day01.py").exists());
    assert!(repo.path().join("python/test_day01.py").exists());
}
#[test] fn scaffold_never_overwrites() {
    let repo = tempfile::tempdir().unwrap();
    render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }).unwrap();
    let path = repo.path().join("haskell/src/Day01/Solution.hs");
    std::fs::write(&path, "-- mine").unwrap();
    let s = render::scaffold(repo.path(), &Ctx { year: 2026, day: Day::new(1) }).unwrap();
    assert!(s.created.is_empty());
    assert_eq!(s.skipped.len(), 5);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "-- mine");
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 3: Write the templates and loaders**

Templates are embedded with `include_str!` and must contain, at minimum: `{{YEAR}}`, `{{DD}}`/`{{DAY}}` where a path or module name is needed; `Day<dd>.Solution` declaring `part1` and `part2`; `app/Day<dd>.hs` a `main` that prints both parts; `Day<dd>Spec.hs` an `hspec` spec that reads `inputs/{{YEAR}}/day{{DD}}/sample.txt`, asserts part 1 equals a placeholder expectation, and is `pendingWith "fill in expected value"` while the sample file is empty; `day<dd>.py` with `parse`, `part1`, `part2` and a `__main__` printing both; `test_day<dd>.py` a `pytest` file skipping when `utils.sample({{YEAR}}, {{DAY}})` is empty and asserting part 1 against a placeholder expectation. `haskell/src/Utils.hs` and `python/utils.py` resolve the repo root by walking up to `mise.toml` and expose `input`/`sample` loaders; `python/pyproject.toml` sets pytest's `testpaths = ["."]` and `pythonpath = ["."]`.

- [ ] **Step 4: Implement `substitute` and `scaffold`**

Single left-to-right pass replacing exactly `{{YEAR}}`, `{{DAY}}`, `{{DD}}` (no regex, no second-order substitution). `scaffold` maps each template to its path per the table in the spec's layout, writes with `create_dir_all` on the parent, and records created/skipped.

- [ ] **Step 5: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add cli haskell python && git commit -m "feat: day templates, placeholder substitution and scaffolding"
```

---

### Task 5: Cabal file generation

**Files:**
- Create: `cli/src/cabal.rs`, `cli/tests/cabal.rs`

**Interfaces:**
- Produces: `cabal::DayEntry { day: Day, has_solution: bool, has_test: bool }`, `cabal::discover(hs_dir: &Path) -> Result<Vec<DayEntry>>`, `cabal::generate(&[DayEntry]) -> String`, `cabal::write(hs_dir: &Path, &[DayEntry]) -> Result<PathBuf>`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/cabal.rs
#[test] fn generate_emits_ordered_library_executable_and_test_suite() {
    let out = cabal::generate(&[DayEntry { day: Day::new(2), has_solution: true, has_test: true },
                                DayEntry { day: Day::new(1), has_solution: true, has_test: true }]);
    let lines: Vec<&str> = out.lines().collect();
    assert!(out.starts_with("-- generated by `aoc`"));
    assert!(out.contains("default-language: GHC2021"));
    assert!(out.contains("ghc-options: -O2 -Wall"));
    assert!(out.contains("Day01.Solution") && out.contains("Day02.Solution"));
    assert!(out.contains("executable day01") && out.contains("executable day02"));
    assert!(out.contains("test-suite day01") && out.contains("test-suite day02"));
    assert!(lines.iter().position(|l| l.contains("executable day01")).unwrap() < lines.iter().position(|l| l.contains("executable day02")).unwrap());
}
#[test] fn day_without_solution_or_absent_test_is_omitted() {
    let out = cabal::generate(&[DayEntry { day: Day::new(3), has_solution: false, has_test: true }]);
    assert!(!out.contains("day03"));
    let out = cabal::generate(&[DayEntry { day: Day::new(4), has_solution: true, has_test: false }]);
    assert!(out.contains("executable day04"));
    assert!(!out.contains("test-suite day04"));
}
#[test] fn discover_sees_app_days_and_reports_companions() {
    let repo = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(repo.path().join("app")).unwrap();
    std::fs::create_dir_all(repo.path().join("src/Day05")).unwrap();
    std::fs::write(repo.path().join("app/Day05.hs"), "main = pure ()").unwrap();
    std::fs::write(repo.path().join("src/Day05/Solution.hs"), "module Day05.Solution where").unwrap();
    let days = cabal::discover(repo.path()).unwrap();
    assert_eq!(days.len(), 1);
    assert_eq!(days[0].day.n(), 5);
    assert!(days[0].has_solution);
    assert!(!days[0].has_test);
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 3: Implement `discover`, `generate`, `write`**

`discover` reads `app/` entries matching `Day<dd>.hs`, and for each sets `has_solution` / `has_test` by existence of `src/Day<dd>/Solution.hs` and `test/Day<dd>Spec.hs`; results sorted by day. `generate` emits the header comment, `cabal-version: 3.0`, `name: aoc-haskell`, `build-type: Simple`, a `common warnings` block (`GHC2021`, `-O2 -Wall`, `base`, `containers`, `text`, `hspec`), then `library` (`hs-source-dirs: src`, `exposed-modules: Utils` plus one `Day<dd>.Solution` per emitting day), then per day an `executable day<dd>` (`main-is: Day<dd>.hs`, `hs-source-dirs: app`, `build-depends: base, aoc-haskell`) and, when `has_test`, a `test-suite day<dd>` (`type: exitcode-stdio-1.0`, `main-is: Day<dd>Spec.hs`, `hs-source-dirs: test`, `build-depends: base, aoc-haskell, hspec`). `write` creates `haskell/` and writes `aoc-haskell.cabal`, returning the path.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: deterministic cabal file generation from day directories"
```

---

### Task 6: Puzzle HTML to Markdown, and the sample block

**Files:**
- Create: `cli/src/prompt.rs`, `cli/tests/fixtures/day01.html`, `cli/tests/fixtures/day05_nocode.html`

**Interfaces:**
- Produces: `prompt::to_markdown_parts(&str) -> Vec<String>`, `prompt::to_prompt_md(&str) -> String`, `prompt::first_code_block(&str) -> Option<String>`.

- [ ] **Step 1: Add fixtures**

`day01.html`: a real-shaped page with `<main><article class="day-desc">` containing an `h2` (`--- Day 1: Example ---`), a paragraph with `<code>` and `<em>`, and a `<pre><code>` block holding two lines plus a trailing newline; a second similar article (`--- Part Two ---`); plus `<nav>` noise outside `main` that must not appear. `day05_nocode.html`: one article, no `pre` block.

- [ ] **Step 2: Write the failing tests**

```rust
// in cli/src/prompt.rs
#[test] fn both_articles_become_markdown_in_order() {
    let md = to_prompt_md(include_str!("../tests/fixtures/day01.html"));
    assert!(md.contains("--- Day 1: Example ---"));
    assert!(md.contains("--- Part Two ---"));
    assert!(md.find("Day 1: Example").unwrap() < md.find("Part Two").unwrap());
    assert!(!md.contains("<article") && !md.contains("<nav"));
}
#[test] fn first_code_block_is_the_sample_verbatim() {
    let sample = first_code_block(include_str!("../tests/fixtures/day01.html")).unwrap();
    assert_eq!(sample, "1\n2\n");
}
#[test] fn no_code_block_means_no_sample() {
    assert!(first_code_block(include_str!("../tests/fixtures/day05_nocode.html")).is_none());
}
```

- [ ] **Step 3: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 4: Implement with `scraper` and `htmd`**

Select `main article.day-desc` in document order, convert each element's inner HTML to Markdown with `htmd`, trim trailing whitespace per article, join with a blank line. `first_code_block` selects the first `main article.day-desc pre code` and returns its text content unchanged; if the element is a bare `pre` with no `code`, fall back to the first `pre`. Return `None` when absent or whitespace-only.

- [ ] **Step 5: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add cli && git commit -m "feat: puzzle html to markdown and sample block extraction"
```

---

### Task 7: Answer verdict parsing

**Files:**
- Modify: `cli/src/prompt.rs`
- Create: `cli/tests/fixtures/answer_{correct,wrong,too_low,too_soon,already_solved,correct_day25}.html`

**Interfaces:**
- Produces: `prompt::VerdictKind { Correct, AlreadySolved, Wrong, TooLow, TooHigh, TooSoon, Unknown }`, `prompt::Verdict { kind: VerdictKind, message: String, wait: Option<String>, part_two: Option<String> }`, `prompt::parse_verdict(&str) -> Verdict`.

- [ ] **Step 1: Add the six fixtures**

Each is the `<main>` of AoC's answer response: `answer_correct.html` with `<p>That's the right answer!</p>` plus the Part 2 article; `answer_correct_day25.html` with the same paragraph and no second article; `answer_wrong.html` with `<p>That's not the right answer.</p>`; `answer_too_low.html` with `<p>That's not the right answer; your answer is too low.</p>`; `answer_too_soon.html` with `<p>You gave an answer too recently; you have 2s left to wait.</p>`; `answer_already_solved.html` with `<p>You've already solved this one.</p>`.

- [ ] **Step 2: Write the failing tests**

```rust
#[test] fn classifies_each_aoc_verdict() {
    let cases = [
        ("answer_correct.html", VerdictKind::Correct),
        ("answer_wrong.html", VerdictKind::Wrong),
        ("answer_too_low.html", VerdictKind::TooLow),
        ("answer_too_soon.html", VerdictKind::TooSoon),
        ("answer_already_solved.html", VerdictKind::AlreadySolved),
    ];
    for (file, kind) in cases {
        let v = parse_verdict(include_str!(concat!("../tests/fixtures/", file)));
        assert_eq!(v.kind, kind, "{file}");
        assert!(!v.message.is_empty(), "{file}");
    }
}
#[test] fn correct_part_one_also_yields_part_two() {
    let v = parse_verdict(include_str!("../tests/fixtures/answer_correct.html"));
    assert!(v.part_two.unwrap().contains("Part Two"));
}
#[test] fn correct_day25_has_no_part_two() {
    let v = parse_verdict(include_str!("../tests/fixtures/answer_correct_day25.html"));
    assert_eq!(v.kind, VerdictKind::Correct);
    assert!(v.part_two.is_none());
}
#[test] fn too_soon_carries_the_wait_text() {
    let v = parse_verdict(include_str!("../tests/fixtures/answer_too_soon.html"));
    assert_eq!(v.wait.as_deref(), Some("2s"));
}
#[test] fn unrecognised_bodies_are_unknown_but_keep_their_text() {
    let v = parse_verdict("<main><p>Something new happened.</p></main>");
    assert_eq!(v.kind, VerdictKind::Unknown);
    assert!(v.message.contains("Something new happened"));
}
```

- [ ] **Step 3: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 4: Implement `parse_verdict`**

Take the `<main>` text, match the phrases in this order — `too recently` → `TooSoon` (wait = the `\d+[sm]` left to wait), `already solved` → `AlreadySolved`, `too low` → `TooLow`, `too high` → `TooHigh`, `not the right answer` → `Wrong`, `right answer` → `Correct` — then set `part_two` to the second article's Markdown when one exists (reuse `to_markdown_parts`). `message` is the article's plain text with whitespace collapsed.

- [ ] **Step 5: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add cli && git commit -m "feat: parse aoc answer verdicts and unlocked part two"
```

---

### Task 8: AoC HTTP client

**Files:**
- Create: `cli/src/fetch.rs`, `cli/tests/fetch_stub.rs`

**Interfaces:**
- Produces: `fetch::Client { }`, `fetch::Client::new(base: impl Into<String>, session: Option<String>, user_agent: impl Into<String>) -> Client`, `Client::input(&self, year: i32, day: Day) -> Result<String>`, `Client::page(&self, year: i32, day: Day) -> Result<String>`, `Client::submit(&self, year: i32, day: Day, part: Part, answer: &str) -> Result<String>`.
- Produces in tests: `cli/tests/support/mod.rs` with `stub(response: &'static str) -> (String /*base url*/, std::sync::mpsc::Receiver<String> /*raw request*/)`.

- [ ] **Step 1: Write the test support stub and failing tests**

```rust
// cli/tests/support/mod.rs — spawns a one-shot TcpListener on 127.0.0.1:0,
// replies with the given raw HTTP response, and sends the received request text on the channel.
// cli/tests/fetch_stub.rs
mod support;
#[test] fn input_sends_session_cookie_and_user_agent() {
    let (base, rx) = support::stub("HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\na1\nb");
    let c = fetch::Client::new(base, Some("s3cr3t".into()), "my-agent");
    assert_eq!(c.input(2026, Day::new(1)).unwrap(), "a1\nb");
    let req = rx.recv().unwrap();
    assert!(req.contains("GET /2026/day/1/input"));
    assert!(req.contains("Cookie: session=s3cr3t"));
    assert!(req.contains("User-Agent: my-agent"));
}
#[test] fn not_unlocked_and_expired_session_are_specific() {
    let (base, _rx) = support::stub("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
    let err = fetch::Client::new(base, Some("s".into()), "ua").input(2026, Day::new(9)).unwrap_err();
    assert!(err.to_string().contains("not unlocked"));
    let (base, _rx) = support::stub("HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n");
    let err = fetch::Client::new(base, Some("s".into()), "ua").input(2026, Day::new(9)).unwrap_err();
    assert!(err.to_string().contains("AOC_SESSION"));
    assert_eq!(err.exit_code(), 2);
}
#[test] fn submit_posts_level_and_trimmed_answer() {
    let (base, rx) = support::stub("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    fetch::Client::new(base, Some("s".into()), "ua").submit(2026, Day::new(3), Part::One, "  42  ").unwrap();
    let req = rx.recv().unwrap();
    assert!(req.contains("POST /2026/day/3/answer"));
    assert!(req.contains("level=1"));
    assert!(req.contains("answer=42") && !req.contains("answer=%2042"));
}
#[test] fn missing_session_names_the_variable() {
    let err = fetch::Client::new("http://127.0.0.1:1", None, "ua").input(2026, Day::new(1)).unwrap_err();
    assert!(err.to_string().contains("AOC_SESSION"));
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 3: Implement the client**

One `ureq::Agent` with a 30s timeout. `input`/`page` are GETs with the cookie and UA; `submit` is `POST /{year}/day/{day}/answer` with a form body (`level=<1|2>&answer=<trimmed, percent-encoded>`). Map 404 on input to `"day N is not unlocked yet"`, 404 on page to `"puzzle page for day N is not available"`, 500 and 302 to `"AoC rejected the session cookie — check AOC_SESSION in .env"`, transport errors to `AppError::network`. Never write a file here; never retry.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: aoc http client for input, puzzle page and submissions"
```

---

### Task 9: Child process runner

**Files:**
- Create: `cli/src/runner.rs`, `cli/tests/runner.rs`

**Interfaces:**
- Produces: `runner::Task { Run, Test, Repl }`, `runner::Invocation { program: String, args: Vec<String>, cwd: PathBuf }`, `runner::invocation(task: Task, lang: Lang, hs_dir: &Path, py_dir: &Path, day: Day) -> Invocation`, `runner::exec(&Invocation) -> Result<i32>`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/runner.rs
fn hs() -> std::path::PathBuf { std::path::PathBuf::from("/repo/haskell") }
fn py() -> std::path::PathBuf { std::path::PathBuf::from("/repo/python") }
#[test] fn haskell_invocations_match_the_command_table() {
    let run = runner::invocation(runner::Task::Run, Lang::Hs, &hs(), &py(), Day::new(1));
    assert_eq!((run.program.as_str(), run.args.clone(), run.cwd.clone()), ("cabal".into(), vec!["run".into(), "day01".into()], hs()));
    let test = runner::invocation(runner::Task::Test, Lang::Hs, &hs(), &py(), Day::new(1));
    assert_eq!(test.args, vec!["test", "day01"]);
    let repl = runner::invocation(runner::Task::Repl, Lang::Hs, &hs(), &py(), Day::new(1));
    assert_eq!(repl.args, vec!["repl", "Day01.Solution"]);
}
#[test] fn python_invocations_match_the_command_table() {
    let run = runner::invocation(runner::Task::Run, Lang::Py, &hs(), &py(), Day::new(7));
    assert_eq!((run.program.as_str(), run.args, run.cwd), ("python".into(), vec!["day07.py".into()], py()));
    let test = runner::invocation(runner::Task::Test, Lang::Py, &hs(), &py(), Day::new(7));
    assert_eq!(test.args, vec!["-m", "pytest", "test_day07.py", "-v"]);
    let repl = runner::invocation(runner::Task::Repl, Lang::Py, &hs(), &py(), Day::new(7));
    assert_eq!(repl.args, vec!["-i", "day07.py"]);
}
#[test] fn exec_propagates_a_failing_child_code() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("fake-cabal");
    std::fs::write(&script, "#!/bin/sh\nexit 7\n").unwrap();
    let mut perms = std::fs::metadata(&script).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    std::fs::set_permissions(&script, perms).unwrap();
    let inv = runner::Invocation { program: script.display().to_string(), args: vec![], cwd: dir.path().into() };
    assert_eq!(runner::exec(&inv).unwrap().exit_code(), 7);
}
#[test] fn exec_reports_a_missing_program_as_3() {
    let inv = runner::Invocation { program: "definitely-not-installed".into(), args: vec![], cwd: "/".into() };
    assert_eq!(runner::exec(&inv).unwrap_err().exit_code(), 3);
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 3: Implement**

`invocation` maps the table exactly as asserted. `exec` runs with `current_dir(&inv.cwd)` and inherited stdio, returning the child's exit code, or `AppError::spawn` when the program cannot start.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: cabal and python child process runner"
```

---

### Task 10: Mentor client and `SKILL.md`

**Files:**
- Create: `cli/src/mentor.rs`, `SKILL.md`, `cli/tests/mentor_stub.rs`, `cli/tests/fixtures/mentor_response.json`

**Interfaces:**
- Produces: `mentor::skill() -> &'static str`, `mentor::request_body(model: &str, lang: Lang, prompt_md: &str, review: Option<&str>) -> serde_json::Value`, `mentor::session_id() -> String`, `mentor::ask(cfg: &Config, prompt_md: &str, review: Option<&str>) -> Result<Option<String>>`, `mentor::render(&self, ...)` → `mentor::with_header(year: i32, day: Day, lang: Lang, model: &str, now: &str, body: &str) -> String`.

- [ ] **Step 1: Write `SKILL.md`**

The anti-spoiler brief from the spec: never emit working solution code or full algorithm bodies (only signatures and stubs), summarise the objective and implicit rules, list 3–5 synthetic edge cases with expected outputs, name 2–3 techniques with a complexity target and Part 2 scaling warning, and list idiomatic modules for the language given. Under 120 lines.

- [ ] **Step 2: Write the failing tests**

```rust
// cli/tests/mentor_stub.rs
mod support;
#[test] fn request_carries_model_skill_and_language_directive() {
    let body = mentor::request_body("deepseek-v4.1-flash", Lang::Hs, "PUZZLE TEXT", None);
    assert_eq!(body["model"], "deepseek-v4.1-flash");
    assert_eq!(body["max_tokens"], 4000);
    let msgs = body["messages"].as_array().unwrap();
    assert!(msgs[0]["content"].as_str().unwrap().contains("advent of code"));
    assert!(msgs[0]["content"].as_str().unwrap().contains("Haskell"));
    assert!(msgs[1]["content"].as_str().unwrap().contains("PUZZLE TEXT"));
}
#[test] fn review_mode_includes_the_solution_source() {
    let body = mentor::request_body("m", Lang::Py, "P", Some("def part1(d): ..."));
    assert!(body["messages"][1]["content"].as_str().unwrap().contains("def part1"));
}
#[test] fn ask_sends_session_header_and_returns_the_body() {
    let (base, rx) = support::stub_llm(include_str!("fixtures/mentor_response.json"));
    let cfg = cfg_with_llm(base, Some("key".into()));
    let md = mentor::ask(&cfg, "P", None).unwrap().unwrap();
    assert!(md.contains("Grid constraints"));
    let req = rx.recv().unwrap();
    assert!(req.contains("POST /chat/completions"));
    assert!(req.contains("x-opencode-session: aoc-"));
    assert!(req.contains("Authorization: Bearer key"));
}
#[test] fn missing_key_skips_without_failing() {
    let cfg = cfg_with_llm("http://127.0.0.1:1".into(), None);
    assert!(mentor::ask(&cfg, "P", None).unwrap().is_none());
}
#[test] fn header_names_day_language_and_model() {
    let out = mentor::with_header(2026, Day::new(2), Lang::Py, "glm-5.3-flash", "2026-12-02 20:11", "BODY");
    assert!(out.starts_with("# Day 02 mentor"));
    assert!(out.contains("Python") && out.contains("glm-5.3-flash") && out.ends_with("BODY"));
}
```

Add `support::stub_llm(json)` beside `stub`, and `support::cfg_with_llm(base, key)` building a `Config` whose root is a tempdir and whose `llm.base_url`/`api_key` are given.

- [ ] **Step 3: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL to compile.

- [ ] **Step 4: Implement**

`request_body`: system = `skill()` + `"\n\nTarget language: "` + language directive (Haskell/Python) + review instruction when `review.is_some()`; user = prompt text, appending the source in a fenced block under `--review`. `session_id` = `"aoc-"` + 32 lowercase hex from `std::time::SystemTime` nanos + pid (no `rand` dependency). `ask` POSTs to `{llm.base_url}/chat/completions` with `Authorization: Bearer`, `x-opencode-session`, and returns `choices[0].message.content`; `None` with a one-line warning when the key is absent; `AppError::network` on transport/HTTP failure. `with_header` yields `# Day {dd} mentor` plus a line of `year · language · model · timestamp`.

- [ ] **Step 5: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add cli SKILL.md && git commit -m "feat: Socratic mentor client for opencode-go"
```

---

### Task 11: `aoc new`

**Files:**
- Create: `cli/src/cmd/mod.rs`, `cli/src/cmd/new.rs`, `cli/tests/new.rs`
- Modify: `cli/src/main.rs`

**Interfaces:**
- Consumes: `render::scaffold`, `cabal::{discover, write}`, `fetch::Client`, `prompt::{to_prompt_md, first_code_block}`, `mentor::{ask, with_header}`.
- Produces: `cmd::new::run(cfg: &Config, day: Day, no_ai: bool) -> Result<()>`.

- [ ] **Step 1: Write the failing tests**

```rust
// cli/tests/new.rs
#[test] fn offline_new_scaffolds_and_writes_no_inputs() {
    let repo = repo_with_mise();
    let out = aoc_cmd(&repo).args(["new", "1", "--offline"]).assert().success();
    assert!(repo.join("python/day01.py").exists());
    assert!(repo.join("haskell/aoc-haskell.cabal").exists());
    assert!(!repo.join("inputs/2026/day01/input.txt").exists());
    assert!(repo.join("inputs/2026/day01/sample.txt").exists());
}
#[test] fn new_fetches_input_prompt_and_sample() {
    let (base, _rx) = support::stub_sequence(&[input_body(), page_body(), llm_body()]);
    let repo = repo_with_mise();
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s")
        .env("AOC_USER_AGENT", "ua").env("AOC_LLM_API_KEY", "k").args(["new", "1"]).assert().success();
    assert_eq!(read(&repo, "inputs/2026/day01/input.txt"), "1\n2\n");
    assert!(read(&repo, "inputs/2026/day01/prompt.md").contains("--- Day 1"));
    assert_eq!(read(&repo, "inputs/2026/day01/sample.txt"), "1\n2\n");
    assert!(read(&repo, "inputs/2026/day01/mentor.md").contains("# Day 01 mentor"));
}
#[test] fn new_keeps_existing_sample_and_input() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.join("inputs/2026/day01/input.txt"), "MINE").unwrap();
    std::fs::write(repo.join("inputs/2026/day01/sample.txt"), "SAMPLE").unwrap();
    let (base, _rx) = support::stub_sequence(&[page_body(), llm_body()]);
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k").args(["new", "1"]).assert().success();
    assert_eq!(read(&repo, "inputs/2026/day01/input.txt"), "MINE");
    assert_eq!(read(&repo, "inputs/2026/day01/sample.txt"), "SAMPLE");
}
#[test] fn zero_byte_input_and_whitespace_sample_are_treated_as_missing() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.join("inputs/2026/day01")).unwrap();
    std::fs::write(repo.join("inputs/2026/day01/input.txt"), "").unwrap();
    std::fs::write(repo.join("inputs/2026/day01/sample.txt"), "\n  \n").unwrap();
    let (base, _rx) = support::stub_sequence(&[input_body(), page_body(), llm_body()]);
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k").args(["new", "1"]).assert().success();
    assert_eq!(read(&repo, "inputs/2026/day01/input.txt"), "1\n2\n");
    assert_eq!(read(&repo, "inputs/2026/day01/sample.txt"), "1\n2\n");
}
#[test] fn unusable_day_exits_2_with_a_reason() {
    let (base, _rx) = support::stub("HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n");
    let repo = repo_with_mise();
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["new", "3", "--no-ai"]).assert().code(2).stderr(predicates::str::contains("AOC_SESSION"));
    assert!(repo.join("python/day03.py").exists());
}
#[test] fn already_fetched_day_survives_a_network_blip() {
    let (base, _rx) = support::stub("HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n");
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.join("inputs/2026/day03")).unwrap();
    std::fs::write(repo.join("inputs/2026/day03/input.txt"), "IN").unwrap();
    std::fs::write(repo.join("inputs/2026/day03/prompt.md"), "PROMPT").unwrap();
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["new", "3", "--no-ai"]).assert().success();
}
#[test] fn mentor_failure_warns_but_succeeds() {
    let repo = repo_with_mise();
    let (base, _rx) = support::stub_sequence(&[input_body(), page_body()]);
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .env("AOC_LLM_API_KEY", "k").env("AOC_LLM_BASE_URL", "http://127.0.0.1:1")
        .args(["new", "1"]).assert().success().stderr(predicates::str::contains("mentor"));
}
```

Helpers in `cli/tests/support/mod.rs`: `repo_with_mise()` (tempdir + empty `mise.toml` + `.git` dir), `aoc_cmd(&Path)`, `read(&Path, &str)`, `stub_sequence(&[&'static str])` (serves N one-shot requests on one listener, in order), `input_body()`, `page_body()`, `llm_body()`.

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL — `aoc new` is unimplemented.

- [ ] **Step 3: Implement `cmd::new::run`**

Order, and it matters: (1) create `inputs/<year>/day<dd>/` and an empty `sample.txt` if absent or whitespace-only; (2) `render::scaffold`; (3) `cabal::discover` + `cabal::write`; (4) unless `--offline`, fetch `input.txt` when absent or whitespace-only, always fetch `prompt.md`, then fill `sample.txt` only if it is still empty, printing one line that the sample was auto-extracted and may need correcting; (5) unless `--no-ai`, read `prompt.md` and call `mentor::ask`, writing `mentor.md` with `with_header` on success and warning (never failing) on failure. Print a one-line summary of created/skipped files. If, after step 4, either `input.txt` or `prompt.md` is missing, return the network error so the process exits 2; otherwise swallow network errors with a warning.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: aoc new scaffolds, fetches and briefs a day"
```

---

### Task 12: `aoc sync` and `aoc mentor`

**Files:**
- Create: `cli/src/cmd/sync.rs`, `cli/src/cmd/mentor.rs`, `cli/tests/sync_mentor.rs`
- Modify: `cli/src/main.rs`, `cli/src/cmd/mod.rs`

**Interfaces:**
- Produces: `cmd::sync::run(cfg: &Config) -> Result<()>`, `cmd::mentor::run(cfg: &Config, day: Day, review: bool) -> Result<()>`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn sync_regenerates_the_cabal_file_from_disk() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "1", "--offline"]).assert().success();
    let cabal = read(&repo, "haskell/aoc-haskell.cabal");
    assert!(cabal.contains("executable day01"));
    std::fs::remove_dir_all(repo.join("haskell/app")).unwrap();
    aoc_cmd(&repo).arg("sync").assert().success();
    assert!(!read(&repo, "haskell/aoc-haskell.cabal").contains("day01"));
}
#[test] fn mentor_rewrites_mentor_md_from_existing_prompt() {
    let repo = repo_with_mise();
    std::fs::create_dir_all(repo.join("inputs/2026/day02")).unwrap();
    std::fs::write(repo.join("inputs/2026/day02/prompt.md"), "PUZZLE").unwrap();
    let (base, _rx) = support::stub_llm(include_str!("fixtures/mentor_response.json"));
    aoc_cmd(&repo).env("AOC_LLM_API_KEY", "k").env("AOC_LLM_BASE_URL", base)
        .args(["mentor", "2"]).assert().success();
    assert!(read(&repo, "inputs/2026/day02/mentor.md").contains("Grid constraints"));
}
#[test] fn mentor_without_a_prompt_says_which_command_to_run_first() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).env("AOC_LLM_API_KEY", "k").args(["mentor", "2"]).assert().code(1)
        .stderr(predicates::str::contains("aoc new 2"));
}
#[test] fn review_mode_includes_the_python_solution() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "2", "--offline"]).assert().success();
    std::fs::write(repo.join("python/day02.py"), "def part1(d):\n    return 1\n").unwrap();
    let dir = repo.join("inputs/2026/day02");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("prompt.md"), "PUZZLE").unwrap();
    let (base, rx) = support::stub_llm(include_str!("fixtures/mentor_response.json"));
    aoc_cmd(&repo).env("AOC_LLM_API_KEY", "k").env("AOC_LLM_BASE_URL", base)
        .args(["mentor", "2", "--review", "--lang", "py"]).assert().success();
    assert!(rx.recv().unwrap().contains("def part1"));
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL.

- [ ] **Step 3: Implement both commands**

`sync`: `cabal::discover` + `cabal::write`, print the path and day count. `mentor`: resolve `prompt.md` for the day (missing → `AppError::usage("no prompt.md for day N — run \`aoc new N\` first")`), read the day's source file for the resolved language only under `--review`, call `mentor::ask`, write `mentor.md`, print the path. Both return `Ok(())` on success.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: aoc sync and aoc mentor commands"
```

---

### Task 13: `aoc run`, `aoc test`, `aoc repl`

**Files:**
- Create: `cli/src/cmd/exec.rs`, `cli/tests/exec_commands.rs`
- Modify: `cli/src/main.rs`, `cli/src/cmd/mod.rs`

**Interfaces:**
- Produces: `cmd::exec::{run, test, repl}(cfg: &Config, day: Day) -> Result<()>`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn run_uses_the_haskell_dir_and_cabal_argv() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "1", "--offline"]).assert().success();
    let log = repo.join("calls.log");
    support::fake_program(&repo, "cabal", &log);
    support::aoc_with_fake_path(&repo).args(["run", "1"]).assert().success();
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "cabal run day01\nhaskell\n");
}
#[test] fn python_test_runs_pytest_in_the_python_dir() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "4", "--offline"]).assert().success();
    let log = repo.join("calls.log");
    support::fake_program(&repo, "python", &log);
    support::aoc_with_fake_path(&repo).args(["test", "4", "--lang", "py"]).assert().success();
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "python -m pytest test_day04.py -v\npython\n");
}
#[test] fn failing_child_exit_code_is_propagated() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "1", "--offline"]).assert().success();
    support::fake_program_exiting(&repo, "cabal", 7);
    support::aoc_with_fake_path(&repo).args(["run", "1"]).assert().code(7);
}
#[test] fn repl_targets_the_solution_module() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "6", "--offline"]).assert().success();
    let log = repo.join("calls.log");
    support::fake_program(&repo, "cabal", &log);
    support::aoc_with_fake_path(&repo).args(["repl", "6"]).assert().success();
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "cabal repl Day06.Solution\nhaskell\n");
}
```

`support::fake_program(root, name, log)` writes an executable script at `<root>/.fakebin/<name>` that appends two lines to the log — `"$(basename \"$0\") $*"` and the parent directory's name — then exits 0; `fake_program_exiting` is the same but exits with the given code; `aoc_with_fake_path(&repo)` returns an `aoc` `Command` with `<root>/.fakebin` prepended to `PATH`.

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL.

- [ ] **Step 3: Implement**

Each command builds `runner::invocation(...)` from `cfg.lang`, `cfg.hs_dir()`, `cfg.py_dir()`, the day, and calls `runner::exec`, converting a nonzero result into the process exit code (not an `AppError`).

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: aoc run, test and repl commands"
```

---

### Task 14: `aoc submit`

**Files:**
- Create: `cli/src/cmd/submit.rs`, `cli/tests/submit.rs`
- Modify: `cli/src/main.rs`, `cli/src/cmd/mod.rs`

**Interfaces:**
- Produces: `cmd::submit::run(cfg: &Config, day: Day, part: Part, answer: &str) -> Result<()>`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn correct_part_one_appends_part_two_to_prompt_md() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "1", "--offline"]).assert().success();
    let prompt = repo.join("inputs/2026/day01/prompt.md");
    std::fs::write(&prompt, "--- Day 1 ---").unwrap();
    let (base, rx) = support::stub(&format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",
        correct_answer().len(), correct_answer()));
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "42"]).assert().success()
        .stdout(predicates::str::contains("right answer").and(predicates::str::contains("aoc mentor 1")));
    let after = std::fs::read_to_string(&prompt).unwrap();
    assert!(after.starts_with("--- Day 1 ---") && after.contains("Part Two"));
    assert!(rx.recv().unwrap().contains("answer=42"));
}
#[test] fn wrong_answer_exits_4_and_says_so() {
    let repo = repo_with_mise();
    let (base, _rx) = support::stub(&format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", wrong_answer().len(), wrong_answer()));
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "7"]).assert().code(4).stdout(predicates::str::contains("not the right answer"));
}
#[test] fn too_soon_exits_5_and_prints_the_wait() {
    let repo = repo_with_mise();
    let (base, _rx) = support::stub(&format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", too_soon().len(), too_soon()));
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "7"]).assert().code(5).stdout(predicates::str::contains("2s"));
}
#[test] fn correct_day25_submit_does_not_touch_prompt_md() {
    let repo = repo_with_mise();
    aoc_cmd(&repo).args(["new", "25", "--offline"]).assert().success();
    let prompt = repo.join("inputs/2026/day25/prompt.md");
    std::fs::write(&prompt, "--- Day 25 ---").unwrap();
    let (base, _rx) = support::stub(&format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", correct_day25().len(), correct_day25()));
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["submit", "25", "1", "5"]).assert().success();
    assert_eq!(std::fs::read_to_string(&prompt).unwrap(), "--- Day 25 ---");
}
#[test] fn answer_is_trimmed_before_submission() {
    let repo = repo_with_mise();
    let (base, rx) = support::stub(&format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", wrong_answer().len(), wrong_answer()));
    aoc_cmd(&repo).env("AOC_BASE_URL", base).env("AOC_SESSION", "s").env("AOC_USER_AGENT", "ua")
        .args(["submit", "1", "1", "  7\n"]).assert().code(4);
    let req = rx.recv().unwrap();
    assert!(req.contains("answer=7"));
    assert!(!req.contains("answer=%20") && !req.contains("answer=+"));
}
```

- [ ] **Step 2: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: FAIL.

- [ ] **Step 3: Implement**

Trim the answer, `fetch::submit`, `prompt::parse_verdict`, print `verdict.message`. `Correct` + `part_two.is_some()` → append the Part Two Markdown to `prompt.md` (create the file if absent) and print `run \`aoc mentor {n}\` for updated notes`. `Rejected` → `Err(AppError::rejected(msg))`; `TooSoon` → `Err(AppError::too_soon(msg, wait))`; `AlreadySolved`/`Unknown` print and exit 0 only for `AlreadySolved`, and `Unknown` returns `AppError::network`. Never retry.

- [ ] **Step 4: Run them**

Run: `cargo test --manifest-path cli/Cargo.toml`. Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add cli && git commit -m "feat: aoc submit posts answers and unlocks part two"
```

---

### Task 15: README, real scaffolding, and the end-to-end smoke

**Files:**
- Create: `README.md`, `.env`
- Modify: `mise.toml` (only if a task step proved it wrong)

**Interfaces:**
- Produces: a repo where `mise run build-cli && aoc new 1 --offline` works from `python/`, and a README that documents the daily loop.

- [ ] **Step 1: Write the end-to-end test**

```rust
// cli/tests/end_to_end.rs — in a temp repo with mise.toml
// 1. `aoc new 1 --offline` from a nested `python/` directory     -> success, 5 files
// 2. `aoc sync`                                                   -> success, cabal lists day01
// 3. `aoc run 1` with a fake `cabal` on PATH                      -> success, cwd is haskell/
// 4. `aoc new 1 --offline` again                                  -> success, 0 files created
```

- [ ] **Step 2: Run it**

Run: `cargo test --manifest-path cli/Cargo.toml --test end_to_end`. Expected: PASS with no code change; if it fails, fix the command it names.

- [ ] **Step 3: Write `README.md` and `.env`**

README: the daily loop in five lines (`aoc new 1`, edit `sample.txt`, `aoc test 1`, `aoc run 1`, `aoc submit 1 1 <answer>`), the `--lang`/`--year`/`--offline` flags, where inputs and secrets live, and that `aoc-haskell.cabal` is generated. `.env`: `AOC_SESSION=` left empty with a comment, and `AOC_LLM_API_KEY=` filled from the local pi config (`~/.pi/agent/auth.json` → `opencode-go.key`), written with mode 600.

- [ ] **Step 4: Verify in the real repo**

Run: `mise run build-cli && mise run test-cli`, then from `python/`: `aoc --version` and `aoc new 1 --offline`. Expected: the binary is on PATH outside `cli/`, a day 1 scaffold appears, and `git status` shows no `inputs/`, no `.env`, no `target/`.

- [ ] **Step 5: Commit**

```bash
git add README.md cli haskell python mise.toml && git commit -m "docs: readme and end-to-end smoke"
```
