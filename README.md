# Advent of Code

Kotlin and Python solutions in one repo, driven by an `aoc` CLI that scaffolds the day,
fetches the puzzle, briefs an LLM mentor without spoiling it, and runs your tests.

## How AI is used here

**The AI does not solve the puzzle.** It is a coach for the moments you are stuck and a
critic for the work you have already finished, because the point is to write the solution
yourself and there is not always an evening to spare.

- **`aoc new` never calls a model.** Scaffolding, fetching and seeding tests are local
  operations; `mentor.md` only appears if you ask for it with `--ai`.
- **`aoc mentor <day>` is the stuck button.** It returns the objective restated, the rules
  easy to misread, three to five synthetic edge cases with expected answers, and the names
  of techniques and library calls that fit — never a working body, never an algorithm you
  could paste. The instructions it runs under are in [`SKILL.md`](SKILL.md), so the
  anti-spoiler rule is written down rather than trusted.
- **`aoc review <day>` is the after button.** Your answer is already in, so the spoiler
  concern is gone: it explains what is slow or unidiomatic, the complexity before and
  after, and what the rewrite trades away, then writes an optimised implementation to its
  own file so you can compare rather than replace.
- **Nothing is submitted, and nothing is automatic.** There is no `submit` command; you
  paste answers into the browser. No model is called unless you run `mentor` or `review`,
  and `--offline` guarantees no network at all.

What leaves the machine: `prompt.md` (public puzzle text) for a briefing, plus your
solution file for a review, sent to the endpoint in `AOC_LLM_BASE_URL` (opencode-go) with
`AOC_LLM_API_KEY`. What comes back is written beside your code, as the `.md` and `_review`
files listed under [Layout](#layout).

## Once

```bash
mise install          # rust, python 3.13, java 21, gradle, kotlin
mise run build-cli    # builds cli/target/release/aoc and puts it on PATH in this repo
mise run install-py   # pytest into python/.venv (uv venvs ship without pip)
cp .env.example .env  # paste AOC_SESSION; AOC_LLM_API_KEY only if you want the mentor
```

`AOC_SESSION` is the `session` cookie from adventofcode.com (DevTools → Application →
Cookies). Without it you still get the puzzle text, `sample.txt` and the seeded tests —
only `input.txt` needs the cookie. `AOC_LLM_API_KEY` is an `oc_sk_…` key for opencode-go.

## An evening

```bash
aoc new 1                     # files, input, prompt, sample; no model call
aoc test 1                    # red, then green as you write part1
aoc run 1                     # the real input: prints the answer(s)
```

The sample test already carries AoC's stated sample answer when the puzzle states one, so
`aoc test` means something from the first run. Paste the Part 1 answer into the browser, then:

```bash
aoc new 1                     # "Part Two unlocked": prompt.md, sample2.txt and the
                              # part-two test are added
aoc mentor 1                  # only when stuck
aoc review 1                  # only after solving
```

`aoc run 1` prints Part One's answer and then Part Two's, one per line with no labels,
skipping Part Two while `part2` is still unimplemented — so a half-written day always runs.

## Commands

| Command | What it does |
| --- | --- |
| `aoc new <day>` | Scaffold or refresh: template files, `input.txt` if missing, `prompt.md`, `sample.txt`, part status. `--force` re-renders templates over existing ones. `--ai` also asks for the briefing. |
| `aoc test <day>` | `python -m pytest test_day<dd>.py -v`, or `gradle test --tests Day<dd>Test` with `--lang kt`. On success with one-part puzzles it nudges you about Part Two. |
| `aoc run <day>` | `python day<dd>.py`, or `gradle -q runDay<dd>`. |
| `aoc repl <day>` | `python -i day<dd>.py`, or `gradle compileKotlin` then `kotlinc -i`. |
| `aoc mentor <day>` | The puzzle briefing. Never solution code. `--review` includes your file for a critique of an unfinished attempt. |
| `aoc review <day>` | Prose plus an optimised implementation in its own file. Meant for after the answer is in. |
| `aoc sync` | Regenerate `build.gradle.kts`/`settings.gradle.kts` from what is on disk. |

## Flags

| Flag | Meaning |
| --- | --- |
| `-l py\|kt`, `--lang` | Language for this command. Default `AOC_LANG`, then `py`. |
| `-y YYYY`, `--year` | Puzzle year. Defaults to the current year. |
| `--offline` | No network at all: scaffold only. |
| `--ai` | Ask for the mentor briefing during `aoc new`. |
| `--force` | Re-render the day's template files, replacing existing ones. Never touches `input.txt`, `prompt.md` or the samples. |

## Layout

```
inputs/<year>/day<dd>/         input.txt sample.txt sample2.txt prompt.md   (gitignored)
python/day<dd>.py              parse / part1 / part2
python/test_day<dd>.py         the sample test
python/utils.py                input loader
python/day<dd>_mentor.md       the Python briefing
python/day<dd>_review.md       the review prose
python/day<dd>_review.py       the optimised rewrite
kotlin/src/main/kotlin/Day<dd>.kt        the same, for Kotlin
kotlin/src/main/kotlin/Day<dd>Mentor.md  Day<dd>Review.md  Day<dd>Review.kt
kotlin/src/test/kotlin/Day<dd>Test.kt
cli/                           the aoc binary, its templates and its tests
```

`inputs/` holds only what AoC served, so it is gitignored and disposable. Everything the
CLI writes *about your code* — the brief, the review prose, the rewrite — sits beside that
code and is yours to commit or not. `kotlin/build.gradle.kts` and `settings.gradle.kts` are
generated from the day sources and must not be edited by hand; `aoc sync` rebuilds them.

## Working on the harness

```bash
mise run build-cli    # rebuild the binary after touching cli/
mise run test-cli     # the CLI's own suite: no network, no JVM, no puzzle data
```

The first Gradle run downloads the Kotlin plugin and JUnit from Maven Central; after that
it is cached and a day runs in about a second.

## When it misbehaves

| Symptom | Cause |
| --- | --- |
| `AoC rejected the session cookie` | `AOC_SESSION` is stale. Re-copy the cookie. |
| `day N is not unlocked yet` | The input does not exist yet; the puzzle page still works. |
| `the model returned an empty reply twice` | The model spent its budget reasoning. Retry, or raise `AOC_LLM_MAX_TOKENS` (default 4000). |
| `no Day<dd>.kt — run aoc new <dd> first` | `aoc run|test|repl` refuses a day that was never scaffolded. |
