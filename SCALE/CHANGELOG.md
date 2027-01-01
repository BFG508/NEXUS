# Changelog

## 1.0.0 - 2026-12-26

### Added

- `roll` evaluates expressions without the interactive session and writes a `scale.rolls.v1` JSON document.
- Seeds, with `--seed` and with `seed N` in the session. The dice are then equal on every JVM.
- The README defines what 1.x keeps stable.

### Changed

- The sources are in `src/` and the tests in `tests/`.
- SCALE runs on Java 11 or newer.

### Fixed

- Entity, environment and macro files are always read as UTF-8, whatever the system uses.

## 0.1.1 - 2026-12-16

### Fixed

- Dice are fair by default (`SecureRandom`). The Kalman fusion concentrated the rolls around the mean; it is now optional with `fusion on`.
- The expected value used by the telemetry and the karma controller is exact for keep and exploding dice.
- Rolls have limits: 1000 dice, 10000 sides, and a keep count between 1 and the number of dice. Sums are checked for overflow.
- Environment files are validated when they load: state names must be unique, every target state must exist, and thresholds go from 1 to 100.
- File names keep their case and entity names can contain spaces.

## 0.1.0

First release.
