import pytest

from day{{DD}} import part1
from utils import sample_text


@pytest.fixture
def sample() -> str:
    text = sample_text({{YEAR}}, {{DAY}})
    if not text.strip():
        pytest.skip("paste the sample into inputs/{{YEAR}}/day{{DD}}/sample.txt")
    return text


def test_part1_sample(sample: str) -> None:
    assert part1(sample) == "TODO"


def test_part1_edge_case() -> None:
    pytest.skip("add a boundary case from the mentor brief")
