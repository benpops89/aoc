"""Day 1 of Advent of Code 2026."""

from utils import input_text


def parse(data: str) -> list[str]:
    return data.splitlines()


def part1(data: str) -> int:
    raise NotImplementedError("part 1")


def part2(data: str) -> int:
    raise NotImplementedError("part 2")


if __name__ == "__main__":
    raw = input_text(2026, 1)
    print("part 1:", part1(raw))
    print("part 2:", part2(raw))
