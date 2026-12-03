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

`AOC_SESSION` is the `session` cookie from adventofcode.com (DevTools → Application →
Cookies). `AOC_LLM_API_KEY` is an `oc_sk_…` key for opencode-go.

## An evening

```bash
aoc new 1          # files, sample.txt, input.txt, prompt.md, mentor.md
$EDITOR inputs/2026/day01/sample.txt
aoc test 1         # gradle test --tests Day01Test, or pytest with --lang py
aoc run 1          # gradle -q runDay01, or python day01.py with --lang py
aoc submit 1 1 42  # Part 1 answer; Part 2 text is saved to prompt.md when it unlocks
aoc mentor 1       # refreshed notes after a submit, or `--review` for a code review
```

`aoc new 1` again after solving Part 1 refreshes `prompt.md`; your code is never touched.

## Flags

| Flag | Meaning |
| --- | --- |
| `-l kt\|py`, `--lang` | Language for this command. Default `AOC_LANG`, then `kt`. |
| `-y YYYY`, `--year` | Puzzle year. Defaults to the current year. |
| `--offline` | No network: scaffold only. |
| `--no-ai` | Skip the mentor on `aoc new`. |

## Layout

```
inputs/<year>/day<dd>/    input.txt, sample.txt, prompt.md, mentor.md   (gitignored)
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
