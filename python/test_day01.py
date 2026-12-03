import pytest

from day01 import part1, part2
from utils import sample2_text, sample_text


@pytest.fixture
def sample() -> str:
    text = sample_text(2026, 1)
    if not text.strip():
        pytest.skip("paste the sample into inputs/2026/day01/sample.txt")
    return text


def test_part1_sample(sample: str) -> None:
    assert part1(sample) == 186276


@pytest.fixture
def sample2() -> str:
    text = sample2_text(2026, 1)
    if not text.strip():
        pytest.skip("no extended sample for this day")
    return text


def test_part2_sample(sample2: str) -> None:
    assert part2(sample2) == 193050


# add a boundary case from the mentor brief here, as another test function.
