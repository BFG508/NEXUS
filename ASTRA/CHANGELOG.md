# Changelog

## 1.0.0 - 2026-12-30

### Added

- Tests against measured stars, the temperatures of Venus, Earth and Mars, and the published habitable zone.
- `generate_planet`, `habitable_zone_boundaries`, `equilibrium_temperature` and `is_habitable` are exported.
- The README defines what 1.x keeps stable.

### Fixed

- The Sun has 5772 K, the value that agrees with its luminosity and radius. It had 5778 K, so every star emitted 0.4% more than its luminosity.
- The astronomical unit has its exact value.
- `scripts/generate_sector.jl` declares `Statistics`, so it runs in an environment that only has this project.
- The system map draws the habitable zone as a whole ring and names the planets. The zone had two gaps, and the names were outside the picture.
- The demo no longer calls the mass generator an initial mass function.

### Changed

- The demo is `examples/orbital_mechanics.jl`.

Temperatures change by about 0.1% for a given seed.

## 0.1.1 - 2026-12-21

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
