"""Day {{DAY}} of Advent of Code {{YEAR}}."""

from utils import input_text


def parse(data: str) -> list[str]:
    return data.splitlines()


def part1(data: str) -> int:
    raise NotImplementedError("part 1")


def part2(data: str) -> int:
    raise NotImplementedError("part 2")


if __name__ == "__main__":
    import sys

    raw = input_text({{YEAR}}, {{DAY}})
    part = sys.argv[1] if len(sys.argv) > 1 else "1"
    print(part1(raw) if part == "1" else part2(raw))
