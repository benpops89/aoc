import pytest

from day01 import part1
from utils import sample_text


@pytest.fixture
def sample() -> str:
    text = sample_text(2026, 1)
    if not text.strip():
        pytest.skip("paste the sample into inputs/2026/day01/sample.txt")
    return text


def test_part1_sample(sample: str) -> None:
    assert part1(sample) == 186276

def test_part2_sample(sample: str) -> None:
    assert part2(sample) == 193050

# add a boundary case from the mentor brief here, as another test function.
