# Changelog

All notable changes to ATLAS are documented here.

## [1.0.0] - 2026-12-24

### Added

- Tests that run the built `atlas` program: exit codes, output, artifact checks and manifests from later HERMES releases.
- On macOS, tests that draw every section of the application, light and dark, in a small and a large window.
- The README states what 1.x keeps compatible.

### Changed

- The folders are `src/`, `tests/` and `examples/`, like in the other projects.
- The macOS application is declared experimental. The library and the command line are the stable part of ATLAS.
- The application fits smaller windows, and its texts can be selected. It opens in front of the other windows, with its menu and a visible Open Run button.
- ATLAS builds with Swift 5.9 or newer.

## [0.1.1] - 2026-12-15

### Fixed

- Artifacts and telemetry come from the run that is being inspected. A copied run used to be checked against the files of the original one.
- A run with failed or blocked steps cannot be reported as succeeded, and the other way round.
- `discover` reports the runs that it cannot read and exits with 1. It used to skip them silently.
- Telemetry events with the same timestamp keep the order of the file.

## [0.1.0] - 2026-09-11

### Added
- Portable `ATLASCore` package for offline inspection of HERMES run manifests.
- Strict support for the `hermes.run_manifest.v1` schema.
- Run and step validation, including dependency and lifecycle consistency checks.
- Deterministic timeline construction from run and step timestamps.
- JSONL telemetry loading with run-ID consistency validation.
- Artifact discovery, relocation-aware path resolution, size checks and SHA-256 verification.
- Run discovery for directories containing multiple HERMES executions.
- Command-line interface with `version`, `validate`, `inspect`, `timeline`, `artifacts` and `discover` commands.
- macOS SwiftUI application target with run loading, overview, timeline and artifact views.
- Unit tests for contracts, validation, timeline ordering, discovery, telemetry and artifact verification.
- Preview HERMES v0.1.0 manifest and telemetry fixtures.

### Boundaries
- ATLAS consumes result/provenance contracts and does not implement scientific models.
- NEXUS-specific scientific adapters remain outside ATLAS under the repository-level `integration/` tree.

### Fixed before release

- Duplicate step names produce validation errors without crashing cycle detection; duplicate dependency edges remain checked for cycles.
- Linux CI builds and tests the portable core/CLI, checks SwiftUI source syntax, and exercises real successful and failed HERMES runs without requiring macOS.
