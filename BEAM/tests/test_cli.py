import json
import subprocess
import sys
from pathlib import Path

import pytest

from beam.array import array_factor, progressive_phase_shift

ROOT = Path(__file__).resolve().parents[1]


def run(request):
    text = request if isinstance(request, str) else json.dumps(request)
    return subprocess.run(
        [sys.executable, "-m", "beam"], input=text, text=True, capture_output=True, cwd=ROOT
    )


def test_gains_match_the_library():
    result = run({
        "frequency_hz": 2.0e9,
        "n_elements": 6,
        "cases": [
            {"target_deg": 75, "realized_angle_deg": 75},
            {"target_deg": 75, "realized_angle_deg": 81},
        ],
    })
    assert result.returncode == 0, result.stderr
    gains = json.loads(result.stdout)["gains"]
    phase = progressive_phase_shift(75, frequency_hz=2.0e9)
    assert gains[0] == pytest.approx(1.0)
    assert gains[1] == pytest.approx(array_factor(81, phase, n_elements=6, frequency_hz=2.0e9))


@pytest.mark.parametrize("request_body", [
    "not json",
    [],
    {"cases": {}},
    {"cases": [{"target_deg": 75}]},
    {"cases": [], "frequency": 1e9},
    {"cases": [{"target_deg": 75, "realized_angle_deg": 75}], "frequency_hz": 0},
])
def test_invalid_requests_fail_without_an_answer(request_body):
    result = run(request_body)
    assert result.returncode == 1
    assert result.stdout == ""
    assert "invalid request" in result.stderr
