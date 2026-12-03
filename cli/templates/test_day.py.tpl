import pytest

from day{{DD}} import part1, part2
from utils import sample2_text, sample_text


@pytest.fixture
def sample() -> str:
    text = sample_text({{YEAR}}, {{DAY}})
    if not text.strip():
        pytest.skip("paste the sample into inputs/{{YEAR}}/day{{DD}}/sample.txt")
    return text


def test_part1_sample(sample: str) -> None:
    assert part1(sample) == {{ANSWER}}


{{PART_TWO_TEST}}
# add a boundary case from the mentor brief here, as another test function.
