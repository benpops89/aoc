# Advent of Code

Haskell and Python solutions in one repo, driven by an `aoc` CLI that scaffolds the day,
fetches the puzzle, briefs an LLM mentor without spoiling it, and runs your tests.

## Once

```bash
mise install          # rust, python, cabal (GHC arrives when you first need it)
mise run build-cli    # builds cli/target/release/aoc and puts it on PATH in this repo
cp .env.example .env  # then paste AOC_SESSION and AOC_LLM_API_KEY
```

`AOC_SESSION` is the `session` cookie from adventofcode.com (DevTools → Application →
Cookies). `AOC_LLM_API_KEY` is an `oc_sk_…` key for opencode-go.

## An evening

```bash
aoc new 1          # files, sample.txt, input.txt, prompt.md, mentor.md
$EDITOR inputs/2026/day01/sample.txt
aoc test 1         # pytest or cabal test, depending on --lang
aoc run 1          # your solution
aoc submit 1 1 42  # Part 1 answer; Part 2 text is saved to prompt.md when it unlocks
aoc mentor 1       # refreshed notes after a submit, or `--review` for a code review
```

`aoc new 1` again after solving Part 1 refreshes `prompt.md`; your code is never touched.

## Flags

| Flag | Meaning |
| --- | --- |
| `-l hs\|py`, `--lang` | Language for this command. Default `AOC_LANG`, then `hs`. |
| `-y YYYY`, `--year` | Puzzle year. Defaults to the current year. |
| `--offline` | No network: scaffold only. |
| `--no-ai` | Skip the mentor on `aoc new`. |

## Layout

```
inputs/<year>/day<dd>/    input.txt, sample.txt, prompt.md, mentor.md   (gitignored)
haskell/src/Day<dd>/      Solution.hs — the logic, exposed as part1/part2
haskell/app/Day<dd>.hs    a main that prints both parts
haskell/test/Day<dd>Spec.hs
python/day<dd>.py         parse/part1/part2
python/test_day<dd>.py
cli/                      the aoc binary, its templates and tests
```

`haskell/aoc-haskell.cabal` is generated from the day directories by `aoc new` and
`aoc sync`. Do not edit it; deleting a day's files and running `aoc sync` removes its
stanzas.

```bash
mise run test-cli     # the CLI's own tests: no network, no GHC needed
```
