The list `.index()` call makes the merge O(n²); a dict keyed by column brings the lookup
down to O(1) and the whole solve to O(n).

```python
def part1_optimised(data: str) -> int:
    total = 0
    for line in data.splitlines():
        total += int(line)
    return total


def part2_optimised(data: str) -> int:
    seen: dict[int, int] = {}
    for index, line in enumerate(data.splitlines()):
        seen.setdefault(int(line), index)
    return len(seen)
```
