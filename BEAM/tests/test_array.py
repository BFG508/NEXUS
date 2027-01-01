import math

import pytest

from beam.array import arrayFactor, halfPowerBeamwidthDeg, progressivePhaseShift


def test_commandedDirectionIsArrayPeak():
    theta = 70.0
    phase = progressivePhaseShift(theta)
    assert arrayFactor(theta, phase) == pytest.approx(1.0, abs=1e-10)


def test_pointingErrorReducesGain():
    target = 90.0
    phase = progressivePhaseShift(105.0)
    assert arrayFactor(target, phase) < 0.5


def test_beamwidthAndInputValidation():
    assert 5.0 < halfPowerBeamwidthDeg() < 20.0
    with pytest.raises(ValueError):
        progressivePhaseShift(90.0, frequencyHz=0)
    with pytest.raises(ValueError):
        arrayFactor(90.0, 0.0, nElements=0)


@pytest.mark.parametrize("frequency", [0.0, -1.0, math.nan, math.inf])
def test_allEquationsRejectInvalidFrequency(frequency):
    for equation in (
        lambda: progressivePhaseShift(90.0, frequencyHz=frequency),
        lambda: arrayFactor(90.0, 0.0, frequencyHz=frequency),
        lambda: halfPowerBeamwidthDeg(frequencyHz=frequency),
    ):
        with pytest.raises(ValueError):
            equation()


@pytest.mark.parametrize("spacing", [0.0, -1.0, math.nan, math.inf])
def test_allEquationsRejectInvalidSpacing(spacing):
    for equation in (
        lambda: progressivePhaseShift(90.0, spacingM=spacing),
        lambda: arrayFactor(90.0, 0.0, spacingM=spacing),
        lambda: halfPowerBeamwidthDeg(spacingM=spacing),
    ):
        with pytest.raises(ValueError):
            equation()


@pytest.mark.parametrize("count", [0, -1, 1.5, True])
def test_invalidElementCountsAreRejected(count):
    with pytest.raises(ValueError):
        arrayFactor(90.0, 0.0, nElements=count)
    with pytest.raises(ValueError):
        halfPowerBeamwidthDeg(nElements=count)


def test_nonfiniteAnglesAreRejected():
    for value in (math.nan, math.inf, -math.inf):
        with pytest.raises(ValueError):
            progressivePhaseShift(value)
        with pytest.raises(ValueError):
            arrayFactor(value, 0.0)
        with pytest.raises(ValueError):
            arrayFactor(90.0, value)
