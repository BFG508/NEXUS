# Changelog

All notable changes to HERMES are documented in this file.

## [1.0.0] - 2026-12-23

### Added

- The README defines the scenario format, the run manifest, the exit codes and what 1.x keeps compatible.
- Tests for the command line, the manifest, the artifacts and the telemetry.

### Changed

- The code is in `src/`, in four packages instead of nine, and the scenarios in `examples/`.
- A wrong command line exits with 2. An invalid scenario or a failed run still exits with 1.

### Fixed

- YAML that the subset does not support, such as block text, anchors or an open quote, is an error. It was read as plain text.
- Asking for the help of a command is not a failure.

## [0.1.1] - 2026-12-14

### Fixed

- Ctrl+C and SIGTERM stop the running step and its child processes, and still finalize the logs, the telemetry and the manifest.
- A timeout stops the whole process tree on Unix, not only the direct child.
- A failed step blocks only the steps that depend on it. Independent steps still run.
- Unknown, repeated or trailing content in JSON and YAML scenarios is an error.
- YAML lists accept quoted commas, and `#` inside a word is text.
- Step names `.` and `..` are rejected, because they would leave the run directory.
- A process that never started has no exit code.

## [0.1.0] - 2026-09-09

### Added

- Versioned HERMES Scenario v1 format with a deliberately small, documented YAML subset and JSON support.
- Scenario validation, dependency checking, deterministic topological planning, and cycle detection.
- Sequential dependency-aware execution of heterogeneous external processes.
- Per-step timeouts, explicit environment overrides, failure propagation, and blocked-step reporting.
- Runtime variable expansion for run, scenario, seed, and per-step artifact paths.
- Structured run directories with stdout/stderr logs, JSONL telemetry, declared artifacts, and SHA-256 checksums.
- Reproducibility metadata including scenario hash, effective seed, deterministic run fingerprint, HERMES version, Go runtime, host platform, and Git provenance when available.
- `validate`, `plan`, `run`, `inspect`, and `version` CLI commands.
- Standard-library-only Go implementation with unit and end-to-end tests.
- NEXUS-level smoke scenario orchestrating the SCALE → SPARTAN → BEAM → LEVI-request adapter chain without embedding NEXUS logic in HERMES itself.

### Boundaries

- HERMES v0.1.0 is a local-process orchestrator. Distributed execution, resumable runs, concurrent branch scheduling, sandboxing, network APIs, and live streaming are intentionally deferred.

### Fixed before release

- Preparation failures record complete attempt timing and step lifecycle telemetry without assigning a process exit code, so ATLAS can validate failed runs.
