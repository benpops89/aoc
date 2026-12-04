# aoc review · day 01 · Python · deepseek-v4.1-flash · 2026-12-04 00:06

def part1_optimised(data: str) -> int:
    import heapq
    import math
    from collections import Counter

    counts = Counter(map(int, data.split()))
    return math.prod(heapq.nlargest(3, counts, key=counts.__getitem__))


def part2_optimised(data: str) -> int:
    import heapq
    import math
    from collections import Counter

    counts = Counter(map(int, data.split()))
    return math.prod(heapq.nsmallest(3, counts, key=counts.__getitem__))


if __name__ == "__main__":
    from utils import input_text

    raw = input_text(2026, 1)
    print("part 1:", part1_optimised(raw))
    print("part 2:", part2_optimised(raw))
