# Changelog

## 0.1.1 - 2026-09-20

### Fixed

- The Markov steady state is solved directly (GTH elimination on the closed class), so slow or stiff chains no longer return the uniform starting vector.
- The transient solver splits long intervals and bounds the truncated tail. Large rate-time products used to lose probability mass.
- OR gates and parallel systems keep small probabilities instead of rounding them to 0 or 1.
- A mean lifetime that overflows is an error instead of `inf`.
- Unknown, repeated or misspelled configuration keys are errors. Seeds above 2^53 keep their exact value in JSON.
- Reports print numbers with full precision.

### Changed

- The version comes from `Cargo.toml`, and a test compares it with `VERSION`.

## 0.1.0 - 2026-09-10

### Added

- Exponential and Weibull lifetime models.
- Series, parallel, and heterogeneous k-out-of-n system reliability.
- Repairable steady-state availability for exponential components.
- Component MTTF calculations.
- Independent-event AND/OR fault trees.
- CTMC generator validation, transient uniformization, and steady-state analysis.
- Reproducible SplitMix64 Monte Carlo mission simulation.
- Wilson 95% confidence intervals.
- TOML/JSON configuration loading and JSON reports.
- `validate`, `analyze`, `monte-carlo`, `demo`, and `version` CLI commands.
- Numerical, edge-case, parser, Markov, fault-tree, Monte Carlo, and CLI tests.
- Dependency-free Monte Carlo benchmark.
