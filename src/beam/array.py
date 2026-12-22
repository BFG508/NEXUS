"""Core uniform-linear-array equations used by BEAM integrations.

The functions intentionally model only the array factor of an ideal uniform
linear array. Element patterns, mutual coupling and RF link budgets are outside
this module and must not be inferred from the returned array factor alone.
"""

from __future__ import annotations

import math

lightSpeed = 299_792_458.0


def _arrayGeometry(frequencyHz: float, spacingM: float | None) -> tuple[float, float]:
    if not math.isfinite(frequencyHz) or frequencyHz <= 0:
        raise ValueError("the frequency must be finite and positive")
    wavelength = lightSpeed / frequencyHz
    spacing = wavelength / 2.0 if spacingM is None else spacingM
    if not math.isfinite(spacing) or spacing <= 0:
        raise ValueError("the spacing must be finite and positive")
    return wavelength, spacing


def _validateElementCount(nElements: int) -> None:
    if isinstance(nElements, bool) or not isinstance(nElements, int) or nElements < 1:
        raise ValueError("the number of elements must be a positive integer")


def _normalizedFactor(psi: float, nElements: int) -> float:
    """Return ``|sin(N psi / 2) / (N sin(psi / 2))|`` for an element phase [rad]."""
    # The factor repeats every 2 pi. Reducing psi keeps the division accurate
    # close to the grating lobes, where the denominator goes to zero.
    half = math.remainder(psi, 2.0 * math.pi) / 2.0
    denom = math.sin(half)
    if denom == 0.0:
        return 1.0
    return min(1.0, abs(math.sin(nElements * half) / (nElements * denom)))


def progressivePhaseShift(
    thetaDeg: float,
    *,
    frequencyHz: float = 1.0e9,
    spacingM: float | None = None,
) -> float:
    """Return progressive phase shift [rad] for steering toward ``thetaDeg``."""
    if not math.isfinite(thetaDeg):
        raise ValueError("the angle must be finite")
    wavelength, spacing = _arrayGeometry(frequencyHz, spacingM)
    k = 2.0 * math.pi / wavelength
    return -k * spacing * math.cos(math.radians(thetaDeg))


def arrayFactor(
    thetaDeg: float,
    phaseShiftRad: float,
    *,
    nElements: int = 10,
    frequencyHz: float = 1.0e9,
    spacingM: float | None = None,
) -> float:
    """Return normalized magnitude of the ideal uniform-linear-array factor."""
    _validateElementCount(nElements)
    if not math.isfinite(thetaDeg) or not math.isfinite(phaseShiftRad):
        raise ValueError("the angle and the phase must be finite")
    wavelength, spacing = _arrayGeometry(frequencyHz, spacingM)

    k = 2.0 * math.pi / wavelength
    psi = k * spacing * math.cos(math.radians(thetaDeg)) + phaseShiftRad
    return _normalizedFactor(psi, nElements)


def halfPowerBeamwidthDeg(
    *,
    nElements: int = 10,
    frequencyHz: float = 1.0e9,
    spacingM: float | None = None,
) -> float:
    """Return the half-power width of the broadside main lobe [deg].

    The edges are the angles where the normalized power falls to one half. The
    result is 180 when the main lobe never falls that low, as with one element
    or with elements that are very close together.
    """
    _validateElementCount(nElements)
    wavelength, spacing = _arrayGeometry(frequencyHz, spacingM)
    if nElements < 2:
        return 180.0

    # The factor falls steadily from 1 to 0 between psi = 0 and the first null.
    low, high = 0.0, 2.0 * math.pi / nElements
    for _ in range(100):
        middle = (low + high) / 2.0
        if _normalizedFactor(middle, nElements) > math.sqrt(0.5):
            low = middle
        else:
            high = middle
    offset = low * wavelength / (2.0 * math.pi * spacing)
    return 180.0 if offset >= 1.0 else 2.0 * math.degrees(math.asin(offset))
