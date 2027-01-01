# Changelog

## 1.0.0 - 2026-12-28

### Added

- `solveTransfer` reads a Lambert transfer from a JSON file and writes the result. The README documents both formats.
- `elementsToState` converts orbital elements to position and velocity.
- Tests against the examples 2-6 and 7-5 of Vallado and the Hohmann transfer.
- Tests for `lambertMinEnergy`, `lambertHodograph`, `computeTBI` and `optimizationSimplex`.
- The README defines what 1.x keeps stable.

### Changed

- Every file, function and variable uses camelCase. `lambertb` is now `lambertBattin`, `lambertmin` is `lambertMinEnergy`, `lambhodograph` is `lambertHodograph`, `kbatt` is `battinK`, `seebatt` is `battinXi`, `findc2c3` is `findC2C3` and `run_demo` is `runDemo`.
- `lambertUniVar` no longer takes the unused search interval `tbi`, and `costDeltaV` no longer takes the unused semi-major axes.
- `func/` is now `src/`. The Live Script and the demonstration are in `examples/`.

## 0.1.1 - 2026-12-18

### Fixed

- `kepler` propagates orbits with radial velocity. It used the radial speed where the equation needs the product of position and velocity, so only launches from an apsis were right. It also reduces closed orbits to one period and keeps the iteration inside a bracket.
- `zonalEquationMotion` uses the gradient of the J3 potential. The equatorial components were divided by one radius too many and the axial one had the wrong sign.
- The Gauss and Battin solvers handle transfers over 180 degrees.
- `lambertUniVar` finds the minimum time of each revolution interval by itself, so both multi-revolution branches work.
- `lambertb` passes the right arguments in its high-energy branch, and its continued fractions converge to rounding error.
- `lambhodograph` no longer needs the Mapping Toolbox.
- `costDeltaV` also tries the high-energy branch.

### Changed

- Every Lambert solver propagates its solution and reports `ok` only if it reaches the target. Otherwise the velocities are `NaN` and the status says why.
- A 180 degree transfer is always an error, because two aligned positions do not define a plane.
- `lambertUniVar` ignores `v1` and `tbi`. They stay in the signature for compatibility.

## 0.1.0

First release.
