# Changelog

## v1.0.0 - 2026-12-31

- The configuration file accepts every field of `SimulationParameters` and the payoffs of the game. It only had eight of them, so spatial, biological and synchronous runs needed Julia code.
- A value of the wrong type is an error that names its key. Fractional integers and booleans are not converted.
- EDEN no longer depends on GLMakie and CairoMakie. The two scripts that draw install them in `scripts/graphics/`, which pins a version of IntervalArithmetic that loads without warnings.
- The README defines the configuration file, the model and what 1.x keeps stable. It replaces the two documents of `docs/`.
- `notebooks/` is now `examples/`. `scripts/bootstrap.jl` is gone, because `Pkg.instantiate()` does the same.

## v0.3.1 - 2026-12-20

- `run_configured.jl` applies the `genome_centers` of its configuration. They used to be ignored.
- Added `initial_genomes` to `SimulationParameters`. A genome outside the region of its doctrine is an error instead of being moved without notice.
- Added `configured_run`, which translates a parsed configuration. Unknown keys are errors.

## v0.3.0 — NEXUS Integration & Inference Release

- Replaced insertion/FIFO-like bounded opponent memory with true least-recently-used behavior.
- Added Student-t and bootstrap confidence intervals for ensemble means.
- Added Wilson intervals for invasion frequency-growth probability.
- Added initial/final invader counts plus separate frequency and absolute growth metrics while retaining `grew` as the frequency-growth compatibility field.
- Strengthened empirical ESS diagnostics with complete resident×invader coverage checks and confidence-bound-aware classification.
- Added controlled ABM-to-replicator convergence studies over population size and selection intensity.
- Added a generic TOML-driven runner for reproducible externally configured scenarios.
- Added repository-level NEXUS contracts/adapters without placing integration code inside the standalone EDEN release.
- Updated model, validation, tests, and presentation for v0.3.0.

## v0.2.0 — Research Prototype

- Added a continuous ethical genome separated from the doctrine tag.
- Replaced O(N²) memory with configurable bounded per-agent memory.
- Added cultural, biological, and hybrid evolution modes.
- Added energy-dependent mortality and reproduction, inheritance, and mutation.
- Added synchronous and asynchronous evolutionary updates.
- Added controlled invasion experiments and an invasibility matrix.
- Added empirical ESS candidates without presenting them as formal ESS proof.
- Added ensembles with standard deviation and 95% confidence intervals.
- Added directional ABM validation against replicator dynamics in the pure binary case.
- Expanded population, birth, death, age, and genome-trait metrics.
- Added biological, spatial, uncertainty, invasion, validation, and benchmark scripts.
- Expanded the test suite and CI.
- Added LICENSE and technical documentation.

## v0.1.0 — Stable Prototype

First functional EDEN core with Prisoner's Dilemma, four doctrines, Fermi cultural evolution, per-opponent memory, energy as a metric, well-mixed mode, GridSpace, ensembles, replicator theory, and Makie visualization.
