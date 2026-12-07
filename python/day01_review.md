# Day 01 review

2026 · Python · deepseek-v4.1-flash · 2026-12-07 23:31

## What's slow or unidiomatic

**`part2` sorts the whole counter.** `Counter(...).most_common()` with no argument is `sorted(items(), key=count, reverse=True)` — O(d log d) time and a fresh O(d) list, where d is the number of *distinct* IDs. You only want three elements; `heapq.nsmallest` gets them in O(d log 3), which is effectively O(d). For a list of a few hundred crates it is invisible; for a real inventory it is the only superlinear step left in the file.

**`parse` is dead and inconsistent.** It returns `list[str]` of `splitlines()`, but both `part` functions ignore it and call `data.split()`. Two different notions of "parse" in one file is a trap for the next day you copy this skeleton.

**The `map`/`itemgetter` chain hides intent.** `math.prod(map(itemgetter(0), ...))` works because `most_common` yields `(element, count)` tuples, but the reader has to reconstruct that. Consuming `(key, count)` pairs directly is equally short and says what it means.

**Parsing twice.** Both parts re-tokenise and re-count the same `data`. Harmless here, but the `try/except NotImplementedError` in `__main__` suggests the skeleton was copied before part 2 existed — worth deleting rather than keeping as a habit.

**Complexity.** Before: part 1 O(n + d log 3), part 2 O(n + d log d) time, O(d) extra list. After: both O(n + d log 3) ≈ O(n), with the only O(d) allocation being the counter you need anyway. The `int` conversion of every token is still O(n) with a real constant; it can be deferred to the three winners only if you are certain no IDs are zero-padded, since `"7"` and `"007"` would otherwise be distinct keys — I kept the conversion so the counting semantics are unchanged.

**What the rewrite gives up.** The `Counter.most_common` one-liner: the replacement lambda is marginally slower per comparison, but it is evaluated over d keys only, never over n tokens. It also gives up nothing in tie behaviour — `heapq.nlargest`/`nsmallest` are documented as equivalent to the sorted slice, so ties at the boundary still resolve to the ID seen first, exactly as `most_common` does. Note the shared edge case: with fewer than three distinct IDs both versions silently return `math.prod` over whatever exists, and over an empty list that is `1`. Assert `d >= 3` if you want that loud.
