# Day 01 mentor

2026 · Python · deepseek-v4.1-flash · 2026-12-04 00:13

## Objective

Read a list of container IDs, count how many times each **distinct** ID occurs, and multiply together the IDs holding the three highest counts. Part 2 asks the same for the three lowest counts. The counts drive the selection; the IDs are what you multiply.

## Constraints and traps

- **Distinct IDs, not entries.** "Three most common IDs" means three different numbers, ranked by frequency. `Counter.most_common(3)` gives that shape; slicing the sorted key list does not.
- **Ties at the cut.** Both parts break if the 3rd and 4th ranked IDs have equal counts — the answer would then depend on your tie-break. The real input is built so each cut is strict; the example confirms it (frequencies 6, 5, 4 / 1, 2, 3). Decide a deterministic rule anyway (`(-count, id)`) and assert the cut is unambiguous before trusting a result.
- **Tie order inside `Counter.most_common(n)`** is a `heapq.nlargest` pass, which is *stable over insertion order* — i.e. first-seen order. Deterministic for a given file, meaningless as an answer. Don't let it silently decide anything.
- **Parse as integers, not strings.** `007` and `7` are the same container type; string keys split them.
- **Multiply IDs, not counts.** `most_common` hands you `(id, count)` pairs.
- **`most_common` has no "least" twin.** The obvious `