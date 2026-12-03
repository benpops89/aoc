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
    print(part1(raw))
    try:
        print(part2(raw))
    except NotImplementedError:
        pass  # part 2 is not written yet
