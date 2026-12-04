# Advent of Code

Kotlin and Python solutions in one repo, driven by an `aoc` CLI that scaffolds the day,
fetches the puzzle, briefs an LLM mentor without spoiling it, and runs your tests.

## Once

```bash
mise install          # rust, python, java 21, gradle, kotlin
mise run build-cli    # builds cli/target/release/aoc and puts it on PATH in this repo
cp .env.example .env  # then paste AOC_SESSION and AOC_LLM_API_KEY
mise run install-py   # pytest into python/.venv (uv venvs ship without pip)
```

Nothing needs the LLM: `aoc new 1 --offline --no-ai` scaffolds a day with no network at
all, and `aoc test 1 --lang py` runs pytest against it. Drop `--offline` once
`AOC_SESSION` is set and the same command also fetches input, prompt and sample.

`AOC_LLM_MAX_TOKENS` (default 4000) is the mentor's reply budget; raise it if a long
puzzle keeps coming back truncated.

`AOC_SESSION` is the `session` cookie from adventofcode.com (DevTools → Application →
Cookies). `AOC_LLM_API_KEY` is an `oc_sk_…` key for opencode-go.

## An evening

```bash
aoc new 1                     # files, input, prompt, sample — no model call
aoc test 1                    # pytest; the expectation is already AoC's stated sample answer
aoc run 1                     # the real input: 8, then 16 once part2 exists
$EDITOR python/day01.py       # kotlin/src/main/kotlin/Day01.kt with --lang kt
aoc test 1                    # green; on success it reminds you about Part Two
```

Paste the Part 1 answer into the browser, then:

```bash
aoc new 1                     # "Part Two unlocked": prompt.md, sample2.txt and the
                              # part-two test are added
aoc mentor 1                  # only when stuck: python/day01_mentor.md
aoc review 1                  # after solving: python/day01_review.md (prose) and
                              # python/day01_review.py (optimised code); with --lang kt,
                              # kotlin/.../Day01Review.md and Day01Review.kt
```

Nothing is submitted from the CLI. `aoc new --force` re-renders the day's four template
files over what is there (and says which ones), leaving `input.txt`, `prompt.md` and
`sample.txt` alone.

## Flags

| Flag | Meaning |
| --- | --- |
| `-l py\|kt`, `--lang` | Language for this command. Default `AOC_LANG`, then `py`. |
| `-y YYYY`, `--year` | Puzzle year. Defaults to the current year. |
| `--offline` | No network: scaffold only. |
| `--ai` | Also ask the model for the mentor briefing on `aoc new`. |
| `--force` | Re-render the day's template files, replacing existing ones. |

## Layout

```
inputs/<year>/day<dd>/    input.txt, sample.txt, sample2.txt, prompt.md (gitignored)
python/day<dd>_mentor.md  the briefing for Python (day<dd>_review.md the same, after review)
kotlin/.../Day<dd>Mentor.md  the same for Kotlin
kotlin/src/main/kotlin/Utils.kt   input loader, shared by every day
kotlin/src/main/kotlin/Day<dd>.kt parse/part1/part2 and a main that prints both
kotlin/src/test/kotlin/Day<dd>Test.kt
python/day<dd>.py         parse/part1/part2
python/test_day<dd>.py
cli/                      the aoc binary, its templates and tests
```

`kotlin/build.gradle.kts` and `kotlin/settings.gradle.kts` are generated from the day
sources by `aoc new` and `aoc sync`; each day gets a `runDay<dd>` task. Do not edit them;
deleting a day's files and running `aoc sync` removes its task. The first Gradle run
downloads the Kotlin plugin and JUnit from Maven Central, after which it is cached.

```bash
mise run test-cli     # the CLI's own tests: no network, no GHC needed
```
