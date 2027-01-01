"""Evaluate ideal array gains from the command line.

``python -m beam`` reads one JSON request from standard input and writes one
JSON answer to standard output. Angles are in degrees from the array axis.

    {"frequency_hz": 1e9, "cases": [{"target_deg": 75, "realized_angle_deg": 78}]}

``n_elements`` and ``spacing_m`` are optional. Each gain is the normalized array
factor at ``realized_angle_deg`` when the array is steered to ``target_deg``.
"""

from __future__ import annotations

import json
import sys

from .array import array_factor, progressive_phase_shift

FIELDS = {"frequency_hz", "spacing_m", "n_elements", "cases"}


def evaluate(request: dict) -> dict:
    """Return the gains for a request."""
    if not isinstance(request, dict) or not isinstance(request.get("cases"), list):
        raise ValueError("the request must be an object with a list of cases")
    unknown = sorted(set(request) - FIELDS)
    if unknown:
        raise ValueError(f"unknown request fields: {unknown}")
    frequency = request.get("frequency_hz", 1.0e9)
    spacing = request.get("spacing_m")
    elements = request.get("n_elements", 10)
    gains = []
    for case in request["cases"]:
        phase = progressive_phase_shift(
            case["target_deg"], frequency_hz=frequency, spacing_m=spacing
        )
        gains.append(
            array_factor(
                case["realized_angle_deg"],
                phase,
                n_elements=elements,
                frequency_hz=frequency,
                spacing_m=spacing,
            )
        )
    return {"frequency_hz": frequency, "n_elements": elements, "gains": gains}


def main() -> int:
    try:
        answer = evaluate(json.load(sys.stdin))
    except (KeyError, TypeError, ValueError) as error:
        print(f"invalid request: {error!r}", file=sys.stderr)
        return 1
    json.dump(answer, sys.stdout, allow_nan=False)
    print()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
