# AoC harness — design

2026-12-01 · status: awaiting approval

## Intent and why

One repo for Advent of Code, solved in Haskell and Python, with a single `aoc` command
that does the boring parts of a day: create the files, fetch the input and the puzzle text,
ask an LLM for a non-spoiling briefing, and run the tests and the solution.

The reason is a specific evening habit: open the laptop after dinner, run one command, and
be solving within a minute. Tooling time comes out of puzzle time, so the harness has to be
worth its own weight on the day it is built, and cheap to change afterwards. The author
enjoys owning this tool, which is why it is a Rust binary in this repo rather than a shell
script or an off-the-shelf fetcher.

Scope of this document: the `aoc` CLI and the repo scaffolding it needs to run. Solving
puzzles, and the algorithm helpers beyond a plain input loader, come later.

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
- Every toolchain (Rust, GHC, Cabal, Python) is pinned in `mise.toml`, and the built
  binary is on `PATH` inside the repo, so `aoc` works in any subdirectory.
- The CLI's own behaviour is testable with no network.
- Changing a template or the Cabal-file logic takes one `mise run build-cli`.

## Non-goals

- **Submitting via the browser.** Cut in favour of `aoc submit` (decided 2026-12-01).
- Local cooldown bookkeeping. AoC's own message is surfaced verbatim; no timer, no cache.
- Leaderboard, stats, or private-leaderboard fetching.
- Fetching days in bulk, or any daemon/background process.
- Submission retries or answer editing after rejection.
- Windows. Linux and macOS only.
- A Python packaging story beyond `pyproject.toml` + `pytest`, and any Haskell helper
  beyond the input loader. Grid/graph helpers get added the day they are first needed.
- Puzzle solutions, templates' content quality, and the algorithm design of any day.

## Anti-goals

These make the work a failure even if everything runs:

- The mentor leaking a working solution, or full algorithm bodies.
- Text surgery on generated files. If the CLI owns a file, it regenerates it wholesale.
- Tests that need the network, a real session cookie, or an installed GHC.
- A harness usable only from inside a `mise` shell, with no clear error anywhere else.
- Output that hides the child process: no capturing `cabal`'s output and reprinting a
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
  (`MissingSessionID`). The value is a routing hint, not a server-side session: probed on
  2026-12-01 with three arbitrary values (a random hex string, a repo-ish tag, and `1`),
  all accepted. No session creation or handshake is needed.
- `cabal test <name>` only works for a named `test-suite` component, never for an
  executable, which is why each day gets its own test-suite and the solution logic lives
  in a library module.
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

## Design

### Repository layout

```
aoc/
├── mise.toml                 # tools, env, PATH, tasks
├── .env                      # AOC_SESSION, AOC_LLM_API_KEY (gitignored)
├── .env.example              # documented keys, no values
├── .gitignore                # inputs/, .env, target/, .venv/, *.hi, *.o
├── README.md                 # the daily loop, three commands
├── SKILL.md                  # mentor instructions, embedded in the binary
├── docs/superpowers/specs/   # this document
├── cli/
│   ├── Cargo.toml
│   ├── templates/
│   │   ├── Solution.hs.tpl   # src/Day<dd>/Solution.hs
│   │   ├── DaySpec.hs.tpl    # test/Day<dd>Spec.hs
│   │   ├── Day.hs.tpl        # app/Day<dd>.hs
│   │   ├── day.py.tpl        # python/day<dd>.py
│   │   └── test_day.py.tpl   # python/test_day<dd>.py
│   └── src/
│       ├── main.rs           # thin: parse, dispatch, map errors to exit codes
│       ├── cli.rs            # clap definitions and value parsing
│       ├── config.rs         # repo root, .env, language, year, paths
│       ├── render.rs         # template embedding and placeholder interpolation
│       ├── cabal.rs          # deterministic aoc-haskell.cabal generation
│       ├── fetch.rs          # input, puzzle page, answer submission
│       ├── prompt.rs         # HTML -> Markdown extraction
│       ├── mentor.rs         # opencode-go client
│       └── runner.rs         # run/test/repl subprocesses
├── inputs/                   # gitignored
│   └── <year>/day<dd>/{input.txt,sample.txt,prompt.md,mentor.md}
├── haskell/
│   ├── aoc-haskell.cabal     # generated by the CLI
│   ├── src/Utils.hs          # hand-written, library component
│   ├── src/Day<dd>/Solution.hs
│   ├── app/Day<dd>.hs
│   └── test/Day<dd>Spec.hs
└── python/
    ├── pyproject.toml        # pytest config, no packaging
    ├── utils.py              # hand-written input loader
    ├── day<dd>.py
    └── test_day<dd>.py
```

`SPEC.md` from the original sketch is dropped: this document is the source of truth, and
README carries the daily loop.

### Commands

Global flags usable before or after the subcommand: `--year/-y <YYYY>` (default: current
local year, via `chrono`), `--lang/-l <hs|py>` (default: `AOC_LANG`, then `hs`), and
`--offline` (skip every network call). Day argument accepts `1` and `01`, validates 1–25.

| Command | Behaviour |
| --- | --- |
| `aoc new <day> [--no-ai]` | Ensure `inputs/<year>/day<dd>/`, then render all five templates for both languages (skipping files that exist) and regenerate `haskell/aoc-haskell.cabal` — all before any network call, so scaffolding never depends on AoC being reachable. Then fetch `input.txt` if missing, refresh `prompt.md`, and fill `sample.txt` if it is missing or empty. Finally run the mentor unless `--no-ai`; mentor failure warns and does not fail the command. |
| `aoc run <day>` | Haskell: `cabal run day<dd>` in `haskell/`. Python: `python day<dd>.py` in `python/`. |
| `aoc test <day>` | Haskell: `cabal test day<dd>`. Python: `pytest test_day<dd>.py -v`. |
| `aoc repl <day>` | Haskell: `cabal repl Day<dd>.Solution` (module-targeted repl). Python: `python -i day<dd>.py`. |
| `aoc submit <day> <part> <answer>` | POST the answer. Print AoC's verdict text. Correct Part 1 also appends Part 2 to `prompt.md` and hints `aoc mentor <day>`. No retries. |
| `aoc mentor <day> [--review]` | Regenerate `mentor.md` from existing `prompt.md`. `--review` also includes the day's current solution file and asks for a style/complexity review. |
| `aoc sync` | Regenerate `aoc-haskell.cabal` (and future generated files) from what is on disk. No network. |

Exit codes: `0` ok · `1` usage or local I/O · `2` network or AoC auth failure · `3` child
process could not be spawned · `4` answer rejected · `5` answer submitted too soon. A child
that ran and failed propagates its own exit code.

`new` reports readiness, not effort: a network failure prints its specific reason as a
warning, and the command exits `2` only if the day is still unusable afterwards (no
`input.txt` or no `prompt.md`). An expired session on day 3 therefore exits `2` with
`prompt.md` missing, while a transient failure on an already-fetched day exits `0` with a
warning. `--offline` skips network steps and always exits `0`.

### Language resolution and paths

`--lang` > `AOC_LANG` > `hs`. Repo root found by walking up to `mise.toml`; all paths are
built from it, so every command works from any subdirectory. `.env` at the root is parsed
as `KEY=VALUE` by the CLI itself (process environment wins), so `aoc` also works outside a
`mise` shell once built; `AOC_SESSION` and `AOC_LLM_API_KEY` may come from either.

### Input and prompt fetching

`ureq` with a 30 s timeout and `User-Agent: AOC_USER_AGENT`. Input: `GET
/{year}/day/{day}/input` with `Cookie: session=…`. Puzzle page: `GET /{year}/day/{day}`,
extract every `main article.day-desc` element with `scraper`, convert each to Markdown with
`htmd`, and join in document order with blank lines. Part 2 appears in `prompt.md` the
moment AoC serves it, so re-running `aoc new` or a correct `aoc submit` both refresh it.
Failures are specific and actionable: missing cookie, expired session, day not unlocked,
404.

`sample.txt` is filled from the first `<pre><code>` block of the puzzle page, and only when
the file is missing or empty; it is never overwritten once it has content. This is a guess
by construction — some days have several blocks, and a few have none — so `new` prints one
line saying the sample was auto-extracted and may need correcting. Templates skip their
sample-based test while `sample.txt` is empty rather than failing.

### Answer parsing

Submission response HTML is classified by matching AoC's own phrases, then split into
verdict and detail. Handled cases: right answer, already solved, not the right answer,
too low, too high (when AoC offers it), too soon with the wait time, and unrecognised
(surfaced raw). Correct Part 1 additionally reuses the same HTML to extract the Part 2
article. Fixture HTML for each case is checked in as test data.

### Cabal generation

`aoc new` and `aoc sync` rewrite `haskell/aoc-haskell.cabal` from the contents of
`haskell/app/Day*.hs`: a `library` exposing `Utils` and one `Day<dd>.Solution` per day, one
`executable day<dd>` and one `test-suite day<dd>` per day, sorted by day, `GHC2021`, `-O2
-Wall`. `Day<dd>.Solution` is required to exist for a day to be emitted. Deleting a day's
files removes its stanzas on the next sync. Hand edits to the file are lost by design; the
header comment says so.

### Templates

Embedded with `include_str!` and interpolated on `{{YEAR}}`, `{{DAY}}` (unpadded),
`{{DD}}` (zero-padded). Both languages are scaffolded regardless of `AOC_LANG`, so a day
can be attacked in either. Each template is deliberately thin: parse, `part1`, `part2`,
and a `main` that prints both, with the sample-based test wired up and one placeholder
edge-case test.

### Mentor

One POST per invocation. System message: `SKILL.md` plus a language directive. User
message: `prompt.md` (plus the solution file under `--review`). Model from `AOC_LLM_MODEL`
(default `deepseek-v4.1-flash`), `max_tokens` 4000, and an `x-opencode-session` header with
an opaque per-invocation value (`aoc-` + random hex); the server accepts anything
non-empty, so there is no handshake to implement. `mentor.md` is written with a short header naming year, day,
language, model, and timestamp. Missing key or HTTP failure: one-line warning, exit 0.

### mise

`[tools]`: `rust = "stable"`, `python = "3.13"`, `ghc = "9.10"`, `cabal = "3.12"`.
`[env]`: `_.file = ".env"`, `_.path = ["cli/target/release"]`, `AOC_LANG = "hs"`,
`AOC_LLM_MODEL`, `AOC_LLM_BASE_URL`, `AOC_USER_AGENT`, and
`_.python.venv = { path = "python/.venv", create = true }`. Tasks: `build-cli`
(`cargo build --release --manifest-path cli/Cargo.toml`) and `test-cli`
(`cargo test --manifest-path cli/Cargo.toml`). Rust is installed up front; GHC, Cabal, and
Python are installed when first needed.

### Testing

Unit tests for placeholder interpolation, Cabal generation (its structure, day ordering, and
idempotency), `.env` parsing,
language precedence, day-argument parsing, and every submission-verdict fixture.
Integration tests drive the binary with `assert_cmd` in a temporary repo, always
`--offline`, covering `new`, `sync`, and stanza removal. `run`/`test`/`repl` are covered by
a fake `cabal`/`python` on `PATH` asserting argv, cwd, and exit-code propagation. Network
paths and the real opencode-go call are exercised only manually, by the author, on a real
day.

### Scaffolding this task also writes

Only what the CLI needs to be real: `haskell/src/Utils.hs` and `python/utils.py` loaders
that resolve `inputs/<year>/day<dd>/input.txt` from the repo root, `python/pyproject.toml`,
`mise.toml`, `.gitignore`, `.env.example`, `README.md`, `SKILL.md`. Plus a populated,
gitignored `.env` with the opencode-go key copied from the local pi config at install time.

## What is left to the builder

Exact crate choices and versions (`clap`, `chrono`, `ureq`, `scraper`, `htmd`, `anyhow`,
plus `assert_cmd`/`tempfile`/`predicates` in dev), the wording of `SKILL.md` and of every
error message, the template bodies' style, the shape of `Utils.hs`/`utils.py` beyond
"reads the input for a given day", and whether the mentor prompt is one big string or a
couple of constants.
