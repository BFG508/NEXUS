import json
import subprocess
import sys
from pathlib import Path

import pytest

from beam.array import arrayFactor, progressivePhaseShift

SOURCE = Path(__file__).resolve().parents[1] / "src"


def run(request):
    text = request if isinstance(request, str) else json.dumps(request)
    return subprocess.run(
        [sys.executable, "-m", "beam"], input=text, text=True, capture_output=True, cwd=SOURCE
    )


def test_gainsMatchTheLibrary():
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
    phase = progressivePhaseShift(75, frequencyHz=2.0e9)
    assert gains[0] == pytest.approx(1.0)
    assert gains[1] == pytest.approx(arrayFactor(81, phase, nElements=6, frequencyHz=2.0e9))


@pytest.mark.parametrize("requestBody", [
    "not json",
    [],
    {"cases": {}},
    {"cases": [{"target_deg": 75}]},
    {"cases": [{"target_deg": 75, "realized_angle_deg": 75, "gain": 1}]},
    {"cases": ["target_deg"]},
    {"cases": [], "frequency": 1e9},
    {"cases": [{"target_deg": 10**400, "realized_angle_deg": 75}]},
    {"cases": [{"target_deg": 75, "realized_angle_deg": 75}], "frequency_hz": 0},
])
def test_invalidRequestsFailWithoutAnAnswer(requestBody):
    result = run(requestBody)
    assert result.returncode == 1
    assert result.stdout == ""
    assert "invalid request" in result.stderr
