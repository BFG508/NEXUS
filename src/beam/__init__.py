"""Reusable numerical core for BEAM."""

from .array import (
    arrayFactor,
    halfPowerBeamwidthDeg,
    progressivePhaseShift,
)

__all__ = ["arrayFactor", "halfPowerBeamwidthDeg", "progressivePhaseShift"]
