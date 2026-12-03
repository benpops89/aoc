"""Shared input loading for Advent of Code solutions."""

from pathlib import Path


def repo_root() -> Path:
    """Walk up from the working directory to the repo root (the dir with mise.toml)."""
    here = Path.cwd().resolve()
    for candidate in (here, *here.parents):
        if (candidate / "mise.toml").is_file():
            return candidate
    raise FileNotFoundError("no mise.toml found — run from inside the repo")


def day_file(year: int, day: int, name: str) -> Path:
    return repo_root() / "inputs" / str(year) / f"day{day:02d}" / name


def input_text(year: int, day: int) -> str:
    return day_file(year, day, "input.txt").read_text()


def sample_text(year: int, day: int) -> str:
    path = day_file(year, day, "sample.txt")
    return path.read_text() if path.exists() else ""


def sample2_text(year: int, day: int) -> str:
    """Part Two's sample when AoC shows a different one, otherwise Part One's."""
    path = day_file(year, day, "sample2.txt")
    return path.read_text() if path.exists() else sample_text(year, day)
