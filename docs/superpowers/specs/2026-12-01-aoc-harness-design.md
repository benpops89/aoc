# AoC harness — design

2026-12-01 · status: approved for the Rust CLI; amended same day to replace Haskell with
Kotlin (see Amendment at the end)

## Intent and why

One repo for Advent of Code, solved in Kotlin and Python, with a single `aoc` command
that does the boring parts of a day: create the files, fetch the input and the puzzle text,
ask an LLM for a non-spoiling briefing, and run the tests and the solution.

The reason is a specific evening habit: open the laptop after dinner, run one command, and
be solving within a minute. Tooling time comes out of puzzle time, so the harness has to be
worth its own weight on the day it is built, and cheap to change afterwards. The author
enjoys owning this tool, which is why it is a Rust binary in this repo rather than a shell
script or an off-the-shelf fetcher.

Scope of this document: the `aoc` CLI and the repo scaffolding it needs to run. Solving
puzzles, and the helpers beyond a plain input loader, come later.

## Goals

- `aoc new <day>` produces everything a day needs, idempotently, in under two seconds
  (excluding network).
- `aoc run|test|repl <day>` execute the right thing for the resolved language from any
  subdirectory of the repo, with the child process's output streamed live and its exit
  code propagated.
- `aoc submit <day> <part> <answer>` posts an answer, reports AoC's verdict in its own
  words, and on a correct Part 1 answer appends Part 2 to `prompt.md` immediately.
- `aoc mentor <day>` writes `mentor.md`: constraints, edge cases, signposts, and never
  solution code.
- Every toolchain (Rust, JVM, Gradle, Kotlin, Python) is pinned in `mise.toml`, and the
  built binary is on `PATH` inside the repo, so `aoc` works in any subdirectory.
- The CLI's own behaviour is testable with no network and no JVM build.
- Changing a template or the build-file logic takes one `mise run build-cli`.

## Non-goals

- **Submitting via the browser.** Cut in favour of `aoc submit`.
- Local cooldown bookkeeping. AoC's own message is surfaced verbatim; no timer, no cache.
- Leaderboard, stats, or private-leaderboard fetching.
- Fetching days in bulk, or any daemon/background process of our own.
- Submission retries or answer editing after rejection.
- Windows. Linux and macOS only.
- A Python packaging story beyond `pyproject.toml` + `pytest`, and any Kotlin helper beyond
  the input loader. Grid/graph helpers get added the day they are first needed.
- Puzzle solutions, templates' content quality, and the algorithm design of any day.

## Anti-goals

These make the work a failure even if everything runs:

- The mentor leaking a working solution, or full algorithm bodies.
- Text surgery on generated files. If the CLI owns a file, it regenerates it wholesale.
- Tests that need the network, a real session cookie, or a JVM.
- A harness usable only from inside a `mise` shell, with no clear error anywhere else.
- Output that hides the child process: no capturing Gradle's output and reprinting a
  summary.

## Constraints

- AoC's API is undocumented HTML scraping over `https://adventofcode.com`, authenticated
  with a `session` cookie, and requires a descriptive `User-Agent`. Inputs and puzzle text
  must not be committed: `inputs/` is gitignored.
- AoC serves "not unlocked yet" as 404 and expired sessions as 500/302 to the login page.
- `aoc submit` is rate-limited by AoC per answer. The CLI must never retry a submission.
- The LLM endpoint is opencode-go: OpenAI-compatible chat completions at
  `https://opencode.ai/inference/go/openai/v1/chat/completions`, bearer auth, and it
  **rejects requests without an `x-opencode-session` header** with HTTP 400
  (`MissingSessionID`). The value is a routing hint, not a server-side session: probed
  with three arbitrary values (a random hex string, a repo-ish tag, and `1`), all accepted.
  No session creation or handshake is needed.
- Gradle has no REPL, so the Kotlin `repl` is `kotlinc -i` against the compiled classes.
- The first Gradle build in a fresh checkout downloads the Kotlin plugin and JUnit from
  Maven Central; after that the build is offline and the daemon makes a run take ~1s.
- Repo root is discovered by walking up from the working directory to the first directory
  containing `mise.toml`.

## Approaches considered

1. **Rust CLI as specified (chosen).** Full control, single binary, templates embedded via
   `include_str!`. Costs one to two evenings before the first puzzle, and a rebuild per
   harness change.
2. **Python `tools/aoc.py` behind mise tasks, Rust later.** Solving on night one, no build
   step. Loses the single-binary goal; risks never porting, and the port would rewrite
   argument handling and error messages.
3. **Existing fetcher (`aoc-cli`) plus thin glue.** Least custom code for input and prompt
   caching, but it assumes a Rust/scaffold layout, has no mentor, and the per-day directory
   layout in this repo would still need its own script. Two tools to configure.

Chosen: 1. The harness is the project the author wants to own; the one extra evening is
the price of not maintaining a script and then rewriting it.

For the Kotlin side (amendment), two ways were considered:

1. **Gradle with a generated `build.gradle.kts` (chosen).** `aoc` scans the day sources and
   emits one `JavaExec` task per day, so `aoc run 1` is `gradle -q runDay01` and
   `aoc test 1` is `gradle test --tests Day01Test`. Keeps "the CLI owns its generated build
   file", gives real per-day tests, and edits do not recompile the world. Costs a Maven
   download on first build and the daemon's startup on each command.
2. **Plain `kotlinc` per day.** No downloads, no daemon, but a 6–10s compile per run and a
   hand-rolled JUnit console launcher.

## Design

### Repository layout

```
aoc/
├── mise.toml                 # tools, env, PATH, tasks
├── .env                      # AOC_SESSION, AOC_LLM_API_KEY (gitignored)
├── .env.example              # documented keys, no values
├── .gitignore                # inputs/, .env, cli/target/, .gradle/, build/
├── README.md                 # the daily loop, three commands
├── SKILL.md                  # mentor instructions, embedded in the binary
├── docs/superpowers/specs/   # this document
├── cli/
│   ├── Cargo.toml
│   ├── templates/
│   │   ├── Day.kt.tpl        # kotlin/src/main/kotlin/Day<dd>.kt
│   │   ├── DayTest.kt.tpl    # kotlin/src/test/kotlin/Day<dd>Test.kt
│   │   ├── day.py.tpl        # python/day<dd>.py
│   │   └── test_day.py.tpl   # python/test_day<dd>.py
│   └── src/
│       ├── main.rs           # thin: parse, dispatch, map errors to exit codes
│       ├── cli.rs            # clap definitions and value parsing
│       ├── config.rs         # repo root, .env, language, year, paths
│       ├── render.rs         # template embedding and placeholder interpolation
│       ├── gradle.rs         # deterministic build.gradle.kts generation
│       ├── fetch.rs          # input, puzzle page, answer submission
│       ├── prompt.rs         # HTML -> Markdown, verdict parsing
│       ├── mentor.rs         # opencode-go client
│       ├── runner.rs         # run/test/repl subprocesses
│       └── cmd/              # one file per subcommand
├── inputs/                   # gitignored: everything AoC served
│   └── <year>/day<dd>/{input.txt,sample.txt,sample2.txt,prompt.md}
├── kotlin/
│   ├── build.gradle.kts      # generated by the CLI
│   ├── settings.gradle.kts   # generated by the CLI
│   ├── src/main/kotlin/Utils.kt
│   ├── src/main/kotlin/Day<dd>.kt
│   └── src/test/kotlin/Day<dd>Test.kt
└── python/
    ├── pyproject.toml        # pytest config, no packaging
    ├── utils.py              # hand-written input loader
    ├── day<dd>.py
    └── test_day<dd>.py
```

### Commands

Global flags usable before or after the subcommand: `--year/-y <YYYY>` (default: current
local year), `--lang/-l <py|kt>` (default: `AOC_LANG`, then `py`), and `--offline` (skip
every network call). Day argument accepts `1` and `01`, validates 1–25.

| Command | Behaviour |
| --- | --- |
| `aoc new <day> [--no-ai]` | Ensure `inputs/<year>/day<dd>/`, then render all four templates, skipping files that exist, and regenerate `kotlin/build.gradle.kts` — all before any network call. Then fetch `input.txt` if missing, refresh `prompt.md`, and fill `sample.txt` if it is missing or empty. Finally run the mentor unless `--no-ai` or `--offline`; mentor failure warns and does not fail the command. |
| `aoc run <day>` | Kotlin: `gradle -q runDay<dd>` in `kotlin/`. Python: `python day<dd>.py` in `python/`. Prints Part One's answer, then Part Two's — and skips Part Two silently while `part2` is still `NotImplementedError`, so a half-written day runs. No labels, so either line can be pasted straight into AoC. |
| `aoc test <day>` | Kotlin: `gradle test --tests Day<dd>Test`. Python: `python -m pytest test_day<dd>.py -v`. |
| `aoc repl <day>` | Kotlin: `kotlinc -i -cp build/classes/kotlin/main` (after `gradle compileKotlin`). Python: `python -i day<dd>.py`. |
| `aoc submit <day> <part> <answer>` | POST the answer. Print AoC's verdict text. Correct Part 1 also appends Part 2 to `prompt.md` and hints `aoc mentor <day>`. No retries. |
| `aoc mentor <day> [--review]` | Regenerate `mentor.md` from existing `prompt.md`. `--review` also includes the day's current solution file and asks for a style/complexity review. |
| `aoc sync` | Regenerate `build.gradle.kts` and `settings.gradle.kts` from what is on disk. No network. |

Exit codes: `0` ok · `1` usage or local I/O · `2` network or AoC auth failure · `3` child
process could not be spawned · `4` answer rejected · `5` answer submitted too soon. A child
that ran and failed propagates its own exit code.

`new` reports readiness, not effort: a network failure prints its specific reason as a
warning, and the command exits `2` only if the day is still unusable afterwards (no
`input.txt` or no `prompt.md`). `--offline` skips network steps and always exits `0`.

### Language resolution and paths

`--lang` > `AOC_LANG` > `py`. Repo root found by walking up to `mise.toml`; all paths are
built from it, so every command works from any subdirectory. `.env` at the root is parsed
as `KEY=VALUE` by the CLI itself (process environment wins), so `aoc` also works outside a
`mise` shell once built; `AOC_SESSION` and `AOC_LLM_API_KEY` may come from either.

### Input and prompt fetching

`ureq` with a 30 s timeout and `User-Agent: AOC_USER_AGENT`. Input: `GET
/{year}/day/{day}/input` with `Cookie: session=…`. Puzzle page: `GET /{year}/day/{day}`,
extract every `main article.day-desc` element with `scraper`, convert each to Markdown with
`htmd`, and join in document order with blank lines. Part 2 appears in `prompt.md` the
moment AoC serves it.

`sample.txt` is filled from the first `<pre><code>` block of the puzzle page, and only when
the file is missing or empty; never overwritten once it has content. This is a guess by
construction, so `new` prints one line saying the sample was auto-extracted. Templates skip
their sample-based test while `sample.txt` is empty rather than failing.

Failures are specific and actionable: missing cookie, expired session, day not unlocked,
404.

### Answer parsing

Submission response HTML is classified by matching AoC's own phrases, then split into
verdict and detail. Handled cases: right answer, already solved, not the right answer,
too low, too high (when AoC offers it), too soon with the wait time, and unrecognised.
Correct Part 1 additionally reuses the same HTML to extract the Part 2 article. Fixture
HTML for each case is checked in as test data.

### Gradle generation

`aoc new` and `aoc sync` rewrite `kotlin/build.gradle.kts` from the contents of
`kotlin/src/main/kotlin/Day*.kt`: the Kotlin JVM plugin pinned to the mise Kotlin version,
Maven Central, `kotlin("test")` for JUnit 5, `jvmToolchain(21)`, and one
`JavaExec` task `runDay<dd>` per day whose `mainClass` is `Day<dd>Kt`. `settings.gradle.kts`
names the project `aoc-kotlin`. Deleting a day's files removes its task on the next sync.
Hand edits to either file are lost by design; the header comment says so.

### Templates

Embedded with `include_str!` and interpolated on `{{YEAR}}`, `{{DAY}}` (unpadded),
`{{DD}}` (zero-padded). Both languages are scaffolded regardless of `AOC_LANG`, so a day
can be attacked in either. Each template is deliberately thin: parse, `part1`, `part2`, and
a `main` that prints Part One's answer and then Part Two's, skipping the second while it is
still unimplemented, the sample-based test
(with its expectation seeded from the puzzle), and a comment where an edge case goes. Tests in both languages skip while the sample is empty.

### Mentor

One POST per invocation. System message: `SKILL.md` plus a language directive naming which
subsection of the skill's per-language section applies. User message: `prompt.md` (plus the
solution file under `--review`). Model from `AOC_LLM_MODEL` (default
`deepseek-v4.1-flash`), `max_tokens` 4000, and an `x-opencode-session` header with an opaque
per-invocation value. The brief is written to `python/day<dd>_mentor.md` or
`kotlin/src/main/kotlin/Day<dd>Mentor.md` — beside the code, because it names that
language's modules and idioms — with a short header naming year, day, language, model and
timestamp. Missing key or HTTP failure: one-line warning, exit 0.

`SKILL.md` is language-agnostic; all language-specific advice lives in its
`## Per-language guidance` section, one `### <Language>` subsection each. Adding a language
means adding a subsection and a `Lang` variant, not rewriting the brief.

### mise

`[tools]`: `rust = "stable"`, `python = "3.13"`, `java = "temurin-21"`, `gradle = "9.9"`,
`kotlin = "2.4"` (the REPL and the plugin version string). `[env]`: `_.file = ".env"`,
`_.path = ["cli/target/release"]`, `AOC_LANG = "kt"`, `AOC_LLM_MODEL`, `AOC_LLM_BASE_URL`,
`AOC_USER_AGENT`, and `_.python.venv = { path = "python/.venv", create = true }`. Tasks:
`build-cli`, `test-cli`. `auto_install` is off, so a missing tool errors with a clear
message instead of a surprise download.

### Testing

Unit tests for placeholder interpolation, Gradle generation (structure, day ordering,
idempotency), `.env` parsing, language precedence, day-argument parsing, and every
submission-verdict fixture. Integration tests drive the binary with `assert_cmd` in a
temporary repo, always `--offline`, covering `new`, `sync`, and stanza removal.
`run`/`test`/`repl` are covered by fake `gradle`/`python` scripts on `PATH` asserting argv,
cwd, and exit-code propagation. Network paths and the real opencode-go call are exercised
only by the author, on a real day.

### Scaffolding this task also writes

Only what the CLI needs to be real: `kotlin/src/main/kotlin/Utils.kt` and
`python/utils.py` loaders that resolve `inputs/<year>/day<dd>/input.txt` from the repo root,
`python/pyproject.toml`, `mise.toml`, `.gitignore`, `.env.example`, `README.md`,
`SKILL.md`. Plus a populated, gitignored `.env`.

## What is left to the builder

Exact crate choices and versions, the wording of `SKILL.md` and of every error message, the
template bodies' style, the shape of `Utils.kt`/`utils.py` beyond "reads the input for a
given day", and whether the mentor prompt is one big string or a couple of constants.

## Amendment, 2026-12-01: Haskell → Kotlin

Haskell was cut before any puzzle was solved: two toolchains (GHC, Cabal) plus a
hand-maintained `.cabal` for a language the author is not fluent in is more friction than
it removes, and the whole point is to be solving on the first evening. Kotlin keeps the
"strict, compiled, one build file" shape with a single JVM toolchain and a generated
`build.gradle.kts` instead of a generated `.cabal`.

What changes: `Lang::Hs` → `Lang::Kt` and `--lang kt`; the `haskell/` tree, its templates,
`Utils.hs`, `cabal.rs` and the `ghc`/`cabal` tools are deleted; `gradle.rs`, `Day.kt.tpl`,
`DayTest.kt.tpl` and `Utils.kt` replace them; `aoc repl` uses `kotlinc -i` because Gradle
has none; `SKILL.md` swaps `### Haskell` for `### Kotlin`.

What does not change: everything in the JSON/HTML/HTTP layer, the exit-code contract, the
scaffold-before-network ordering, the readiness rule, and the generated-file philosophy.

## Amendment 2, 2026-12-01: the solving loop, not the submission loop

Decisions taken after the first Kotlin day, from walking through an actual evening:

- **`aoc submit` is removed**, with everything that existed only for it: `fetch::submit`,
  the verdict parser (`parse_verdict`, the six answer-page fixtures, `wait_text`), and exit
  codes 4 (rejected) and 5 (too soon). Answers are pasted into the browser. The CLI's exit
  codes are then 0 ok · 1 usage/IO · 2 network/auth · 3 child not spawned · the child's own
  code.
- **Part Two arrives through `aoc new`**, which already refetches the puzzle page. Nothing
  is remembered locally: `new` counts the `<article class="day-desc">` blocks it just
  fetched and reports `Part One only — AoC hasn't accepted Part 1 yet` or
  `Part Two unlocked — prompt.md updated`. A passing sample test is not a signal; it only
  proves the code matches the expectation the author wrote.
- **`aoc run` prints the answers alone**: Part One, then Part Two when it exists, with no
  labels, one per line, ready to paste. Part Two is skipped rather than raising while
  `part2` is still a stub, so a half-written day always runs.
- **Part Two's test arrives on the next `aoc new`.** Once the page serves Part Two, the CLI
  reads that article's own answer and its own sample block, writes `sample2.txt` when the
  sample is extended, and re-seeds the day's tests with both `test_part1_sample` and
  `test_part2_sample`. Seeding still stops at the first file the author has touched; when
  that happens the command prints the Part Two answer so it can be added by hand.
- **`aoc test` nudges once it passes** and `prompt.md` still holds a single part:
  `tests pass — if AoC accepted Part 1, run aoc new N for Part Two`. Local read, no
  network, printed only on success.
- **The mentor is opt-in.** `aoc new` never calls the model; `--ai` asks it to, and
  `--no-ai` disappears. The stuck-at-9pm path is `aoc mentor <day>`, unchanged.
- **`aoc new --force`** re-renders the four template files over whatever is there and prints
  each path it replaced. It never touches `input.txt`, `prompt.md` or `sample.txt`, which
  have their own rules (fetch-if-missing, always-refetch, fill-if-empty).
- **The sample assertion is seeded with AoC's own answer.** When the Part 1 description states
  it ("the answer would be `24000`", "the answer is *mzfs*"), `aoc new` reads it out of the
  prompt and writes it into both test files, so the first `aoc test` is a real check rather
  than `== "TODO"`. It only ever touches a test file that is still byte-identical to what
  `scaffold` wrote, and only accepts a short, answer-shaped token — otherwise it leaves
  `"TODO"` in place. Part 2 is not seeded: its sample is often different.
- **Templates ship without an edge-case placeholder.** Both languages keep the sample test
  and one comment saying where a boundary case goes. Edge cases come from the mentor brief
  when the author wants them, not as skipped tests on day one.
- **Python is the default language**: a day is tried in Python first, and Kotlin is the
  deliberate detour (`--lang kt`, or `AOC_LANG`). Everything else is symmetric: both trees
  are scaffolded for every day either way.
- **`aoc review <day>`** is the post-solve command: it sends `prompt.md` plus the day's
  solution, prints the model's prose, and writes the optimised code to its own file —
  `python/day<dd>_review.py` or `kotlin/src/main/kotlin/Day<dd>Review.kt` — never into the
  author's file. The file gets a header comment, the model's functions
  (`part1_optimised`/`part2_optimised`, Kotlin `part1Optimised`/`part2Optimised`, no imports,
  fully-qualified JDK names), and a CLI-generated `main` that prints both parts so the two
  files can be run and compared. `gradle::discover` ignores `Day<dd>Review.kt` and pytest
  ignores `day<dd>_review.py`, so neither enters the build or the suite. The prose is also
  kept, in `python/day<dd>_review.md` / `kotlin/src/main/kotlin/Day<dd>Review.md`, beside
  the code it is about. No code block in
  the reply is an error (exit 2), not a silent success.
- **The anti-spoiler rule stays tied to the command**: `mentor` never emits solution code;
  `review` is the only place that may rewrite one, because its whole premise is that the
  answer is already in.

Deliberately **not** done now: multi-year layouts. When it happens, the chosen shape is
language-first with a year package (`python/y2026/day01.py`, `kotlin/src/main/kotlin/y2026/`
with `package y2026`, Gradle task `runY2026D01`, `__init__.py` in each year so pytest does
not collide). Today's flat `python/day01.py` and `kotlin/.../Day01.kt` stay.
