# aoc review · day 01 · Python · deepseek-v4.1-flash · 2026-12-07 23:31

def part1_optimised(data: str) -> int:
    import heapq
    from collections import Counter
    from math import prod

    counts = Counter(map(int, data.split()))
    best = heapq.nlargest(3, counts.items(), key=lambda kv: kv[1])
    return prod(item_id for item_id, _ in best)


def part2_optimised(data: str) -> int:
    import heapq
    from collections import Counter
    from math import prod

    counts = Counter(map(int, data.split()))
    worst = heapq.nsmallest(3, counts.items(), key=lambda kv: kv[1])
    return prod(item_id for item_id, _ in worst)


if __name__ == "__main__":
    from utils import input_text

    raw = input_text(2026, 1)
    print("part 1:", part1_optimised(raw))
    print("part 2:", part2_optimised(raw))
