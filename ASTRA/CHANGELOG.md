# Changelog

## 0.1.1 - 2026-09-17

### Fixed

- A seed fixes the whole system. `system_summary` and `plot_system` used to draw random numbers, so reading a system twice gave two different civilizations.
- Species names use the constellation of the star. Every species was called "The ar..." before.
- The documentation gives the habitable range that the code uses, 250 K to 360 K, and the real module name, `astra`.
- `generate_system` rejects planet counts outside 0 to 25.

### Changed

- Every generator accepts an `rng`. `System` stores the civilization of each planet.
- The same seed gives the same first star and planets as 0.1.0, but the following systems of a sector differ.

## 0.1.0

First release.
