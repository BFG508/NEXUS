# Changelog

## 0.1.1 - 2026-12-16

### Fixed

- Dice are fair by default (`SecureRandom`). The Kalman fusion concentrated the rolls around the mean; it is now optional with `fusion on`.
- The expected value used by the telemetry and the karma controller is exact for keep and exploding dice.
- Rolls have limits: 1000 dice, 10000 sides, and a keep count between 1 and the number of dice. Sums are checked for overflow.
- Environment files are validated when they load: state names must be unique, every target state must exist, and thresholds go from 1 to 100.
- File names keep their case and entity names can contain spaces.

## 0.1.0

First release.
