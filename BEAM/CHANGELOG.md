# Changelog

## 1.0.0 - 2026-12-22

### Added

- Tests against closed-form results: the direct sum of the elements, nulls, endfire steering, grating lobes, symmetry and beamwidths.
- The README states what 1.x keeps compatible.

### Changed

- Every function, parameter and variable uses camelCase, such as `arrayFactor` and `nElements`. The fields of the JSON format are the same.
- The package moved to `src/beam/` and the notebook to `examples/`. `pyproject.toml` replaces the requirements files and the setup scripts.
- Each case of a `python -m beam` request needs exactly `target_deg` and `realized_angle_deg`.
- BEAM runs on Python 3.9 or newer.

### Fixed

- `halfPowerBeamwidthDeg` finds the exact half-power angles. The old formula only holds for long arrays: it gave 50.8 degrees for two elements at half a wavelength, and the answer is 60.
- The array factor stays accurate next to the grating lobes.
- A number that is too large in a request is an invalid request, not a crash.

## 0.1.1 - 2026-12-12

### Added

- `python -m beam` reads a JSON request and returns the gains, so other programs can use the array model without importing it.

## 0.1.0

First release.
