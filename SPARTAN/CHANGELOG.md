# Changelog

## 1.0.0 - 2026-12-27

### Added

- `spartan_action_tool` applies a directive to an asset without the interactive terminal.
- `spartan_core --init` creates the database without a terminal.
- Tests for the interactive terminal, repeated assets, repeated queues, damaged databases and wrong arguments.
- The README defines the record format, the directives and the exit codes that 1.x keeps stable.

### Changed

- The physics routine lives in `spartan_physics.cbl`, which the core and the action tool include.
- The generator and the tests are written in Rust, so the project no longer needs Python. `cargo run -- generate` replaces `spartanGen.py`, and a seed gives different records than before.
- `cargo run -- build` compiles the COBOL programs, which are now in `src/`, without warnings, on Linux and macOS.

### Fixed

- The audit tool stops with an error when it cannot read the database or write the report. A read error could repeat for ever.
- The snapshot tool checks the first read.
- The terminal says so when a change could not be saved.

## 0.1.1 - 2026-12-17

### Fixed

- The physics routine no longer overflows for action magnitudes above 99.
- The core validates the whole `spartan_init.txt` before it creates the database. A bad record used to leave a partial database behind.
- The import tool validates the whole queue first and keeps it if anything fails. It used to empty the queue even after an error.
- The import, snapshot and audit tools exit with 1 when the database is missing or a file operation fails.
- `spartanGen.py` exits with 1 when it cannot write its file.

## 0.1.0

First release.
