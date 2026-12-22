"""Compare the array model with closed-form results of array theory.

Angles are measured from the array axis, so broadside is 90 degrees.
"""
import cmath
import math

import pytest

from beam.array import lightSpeed, arrayFactor, halfPowerBeamwidthDeg, progressivePhaseShift

FREQUENCY = 1.0e9
WAVELENGTH = lightSpeed / FREQUENCY


def directSum(theta, phase, n, spacing):
    """Add the contribution of each element, without the closed form."""
    psi = 2 * math.pi / WAVELENGTH * spacing * math.cos(math.radians(theta)) + phase
    return abs(sum(cmath.exp(1j * i * psi) for i in range(n))) / n


@pytest.mark.parametrize("n", [1, 2, 5, 10, 32])
@pytest.mark.parametrize("spacing", [0.25, 0.5, 1.0, 1.7])
@pytest.mark.parametrize("target", [0.0, 50.0, 90.0])
def test_closedFormEqualsTheSumOfTheElements(n, spacing, target):
    spacingM = spacing * WAVELENGTH
    phase = progressivePhaseShift(target, spacingM=spacingM)
    for theta in range(0, 181, 3):
        assert arrayFactor(theta, phase, nElements=n, spacingM=spacingM) == pytest.approx(
            directSum(theta, phase, n, spacingM), abs=1e-12
        )


@pytest.mark.parametrize("m", [1, 2, 3, 4])
def test_broadsideNulls(m):
    # cos(theta) = m * wavelength / (N d)
    n = 10
    theta = math.degrees(math.acos(m * 2 / n))
    assert arrayFactor(theta, 0.0, nElements=n) == pytest.approx(0.0, abs=1e-12)


def test_endfireSteeringPeaksOnTheAxis():
    spacingM = WAVELENGTH / 4
    phase = progressivePhaseShift(0.0, spacingM=spacingM)
    assert phase == pytest.approx(-math.pi / 2)
    assert arrayFactor(0.0, phase, nElements=8, spacingM=spacingM) == pytest.approx(1.0)
    # kd = pi / 2 places the back direction on a null of an 8 element array.
    assert arrayFactor(180.0, phase, nElements=8, spacingM=spacingM) == pytest.approx(0.0, abs=1e-12)


def test_gratingLobes():
    # One wavelength of spacing repeats the broadside lobe along the axis.
    for theta in (0.0, 180.0):
        assert arrayFactor(theta, 0.0, spacingM=WAVELENGTH) == pytest.approx(1.0)
    # Two wavelengths also repeat it at 60 and 120 degrees.
    for theta in (60.0, 120.0):
        assert arrayFactor(theta, 0.0, spacingM=2 * WAVELENGTH) == pytest.approx(1.0)
    # Half a wavelength has no grating lobe at broadside.
    assert arrayFactor(0.0, 0.0) < 0.3


def test_broadsidePatternIsSymmetric():
    for offset in range(0, 91, 5):
        assert arrayFactor(90 - offset, 0.0) == pytest.approx(arrayFactor(90 + offset, 0.0), abs=1e-12)


def test_twoElementBeamwidthIsExactlySixtyDegrees():
    # The factor is |cos(psi / 2)|, so half power is psi = pi / 2.
    assert halfPowerBeamwidthDeg(nElements=2) == pytest.approx(60.0, abs=1e-9)


@pytest.mark.parametrize("n", [2, 3, 10, 100])
def test_beamwidthEdgesHaveHalfThePower(n):
    edge = 90 + halfPowerBeamwidthDeg(nElements=n) / 2
    assert arrayFactor(edge, 0.0, nElements=n) ** 2 == pytest.approx(0.5, abs=1e-9)


def test_longArraysApproachTheTextbookBeamwidth():
    # 0.886 wavelength / (N d) is the known limit for long uniform arrays.
    expected = math.degrees(0.8859 * 2 / 200)
    assert halfPowerBeamwidthDeg(nElements=200) == pytest.approx(expected, rel=1e-3)


def test_beamwidthIsTheHalfCircleWhenPowerNeverHalves():
    assert halfPowerBeamwidthDeg(nElements=1) == 180.0
    assert halfPowerBeamwidthDeg(nElements=2, spacingM=WAVELENGTH / 10) == 180.0
