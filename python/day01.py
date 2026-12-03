"""Day 1 of Advent of Code 2026."""

from utils import input_text
from collections import Counter


def parse(data: str) -> list[str]:
    return data.splitlines()


def part1(data: str) -> int:
    ids = data.split()
    most_common = Counter(ids).most_common(3)
    
    return int(most_common[0][0]) * int(most_common[1][0]) * int(most_common[2][0])


def part2(data: str) -> int:
    ids = data.split()
    most_common = Counter(ids)

    print(most_common)
    
    #return int(most_common[0][0]) * int(most_common[1][0]) * int(most_common[2][0])


if __name__ == "__main__":
    raw = input_text(2026, 1)
    print("part 1:", part1(raw))
    print("part 2:", part2(raw))
