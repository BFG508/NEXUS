<p><img src="brand/logo.svg" alt="SPARTAN logo" width="96"></p>

# SPARTAN
**S**ystem for **P**arsing, **A**nalysis, and **R**outing of **T**actical **A**erospace **N**odes

SPARTAN is a COBOL prototype that emulates a legacy aerospace tactical command terminal. It combines fixed-width telemetry generation, an indexed operational database, an interactive COBOL text interface, explicit import/snapshot tooling, and a small internal physics routine.

The project is intended to demonstrate legacy-style persistence, fixed-format interoperability, COBOL subprograms, and NEXUS tactical-state experiments. Its tactical and physics behavior is deliberately simplified and must not be interpreted as operational mission software or validated aerospace performance analysis.

## Core capabilities

### Indexed operational database

`spartan_core.cbl` converts bootstrap fixed-width records into a COBOL indexed file (`ORGANIZATION IS INDEXED`) keyed by asset identifier. Once initialized, that indexed database is the authoritative operational state.

The indexed-file implementation enables direct keyed record access rather than requiring a full sequential scan for every asset lookup.

### Interactive tactical terminal

The core program uses COBOL `SCREEN SECTION` constructs to render an interactive terminal, display asset state, collect action codes, and update operational records.

### Internal physics subprogram

The core demonstrates COBOL subprogram/data-passing patterns using `CALL`, `LINKAGE SECTION`, by-reference state updates, and by-content inputs for simplified tactical recalculation.

The calculation is a project demonstration, not a high-fidelity spacecraft dynamics model.

### Directives without the terminal

`spartan_action_tool` applies one refuel or damage directive to one asset, with the same physics as the terminal, and prints the new record:

```bash
bin/spartan_action_tool SPT-1234 D 15
```

### Fixed-width import and snapshot tools

SPARTAN separates bootstrap, live state, integration queue, and read-only interchange:

```text
spartan_init.txt       bootstrap input only
spartan_tactical.dat   authoritative indexed operational database
spartan_import.txt     queued fixed-width updates from integrations
spartan_snapshot.txt   refreshed read-only interchange snapshot
```

`spartan_import_tool.cbl` applies queued updates to the live indexed database. `spartan_snapshot_tool.cbl` exports the current authoritative state for sibling read-only analyses.

### Audit reporting

`spartan_audit_tool.cbl` reads the indexed state sequentially and produces a human-readable audit representation.

### Bootstrap records

`src/main.rs` is a small Rust program without dependencies. `generate` writes mock records for a new database, always the same ones for a seed. `build` compiles the five COBOL programs.

## Persistent-state contract

Once `spartan_tactical.dat` exists, it is the authoritative state. `spartan_init.txt` must not be treated as a continuously synchronized copy.

Sibling projects must not rewrite the live database or bootstrap file directly. They queue fixed-width changes in:

```text
spartan_import.txt
```

Apply queued changes explicitly:

```bash
bin/spartan_import_tool
```

Before a read-only sibling analysis, refresh:

```bash
bin/spartan_snapshot_tool
```

The import tool checks the whole queue first. If a record is wrong or a write fails, it exits with 1 and keeps the queue. If an asset appears twice, the last record wins, and running the same queue again gives the same state. The other tools also exit with 1 when the database is missing or a file operation fails.

This makes the state transition explicit and avoids ambiguity between bootstrap data and live indexed state.

## NEXUS integration

SPARTAN owns tactical asset persistence and its fixed-width import/snapshot formats. Repository-level adapters under `../integration/` normalize an exported snapshot as `nexus.tactical_state.v1`; stochastic events can then be applied explicitly before BEAM or other consumers evaluate the resulting state.

The standalone SPARTAN release contains no sibling-project integration code. External changes must enter through the documented import/snapshot boundary rather than by editing bootstrap files behind the active database.

## Reproducibility

Keep bootstrap inputs, queued import records, and snapshots associated with the scenario under test. The binary indexed database is runtime state and is not intended as the only reproducibility artifact.

For a reproducible study, record:

- source/bootstrap payload;
- ordered import queue applied;
- resulting snapshot;
- compiler/runtime version;
- seed of the generated records;
- Git commit/tag.

## Requirements

- GnuCOBOL 3.1 or newer.
- Rust 1.74 or newer for the generator, the build command and the tests. They use no other crate.

```bash
cd SPARTAN
cargo run -- build
```

This compiles the five programs into `bin/`, and a warning stops the build. Without Rust, run `cobc -x -free -o spartan_core spartan_core.cbl` inside `src/`, and the same for the other four programs.

## Repository structure

```text
SPARTAN/
├── README.md, CHANGELOG.md, VERSION
├── Cargo.toml, Cargo.lock
├── brand/logo.svg
├── src/
│   ├── main.rs                    Build command and generator of bootstrap records
│   ├── spartan_core.cbl           Indexed database and interactive terminal
│   ├── spartan_physics.cbl        Rules of the directives, shared by two programs
│   ├── spartan_action_tool.cbl    One directive from the command line
│   ├── spartan_import_tool.cbl    Apply queued fixed-width updates
│   ├── spartan_snapshot_tool.cbl  Export the authoritative state
│   └── spartan_audit_tool.cbl     Report of the indexed state for people
└── tests/spartan.rs               Tests of the generator and the compiled programs
```

Runtime files such as `spartan_init.txt`, `spartan_import.txt`, `spartan_snapshot.txt`, and `spartan_tactical.dat` are generated/local state and are ignored by Git.

## Usage

Generate bootstrap telemetry:

```bash
cargo run -- generate --records 200 --seed 42
```

Every program reads and writes its files in the current directory. Launch the core:

```bash
bin/spartan_core
```

`bin/spartan_core --init` only creates the database from `spartan_init.txt` and ends. It needs no terminal, and fails if the database exists.

Apply queued NEXUS records and refresh a consumer snapshot:

```bash
bin/spartan_import_tool
bin/spartan_snapshot_tool
```

Run a human-readable audit:

```bash
bin/spartan_audit_tool
```

## Tests and CI

```bash
cd SPARTAN
cargo test
```

The tests compile the COBOL programs and run them, the interactive terminal included. They need GnuCOBOL and the `script` command, from util-linux or macOS. `.github/workflows/spartan.yml` runs them on Ubuntu and macOS with the format and lint checks.

A successful compile/test validates the checked software paths; it does not establish operational correctness of the tactical/physics model.

## Stability

SPARTAN 1.x keeps these stable:

| Interface | Definition |
| --- | --- |
| Record of `spartan_init.txt`, `spartan_import.txt` and `spartan_snapshot.txt` | 28 characters: type (10), identifier (10), integrity 000-100 (3) and delta-v 00000-99999 (5). Text is padded with spaces and numbers with zeros |
| Directives | `R` adds the value to the integrity and 50 times the value to delta-v. `D` subtracts the value and 25 times the value. Both results stay inside their range |
| Programs | The names, arguments and files of the five COBOL programs, and the arguments of `build` and `generate`. Exit codes are 0 for success, 1 for a failure and 2 for wrong arguments |

The delta-v field has no physical unit: it is a margin of the demonstration. The format of `spartan_tactical.dat` depends on the GnuCOBOL installation, so move data between machines with a snapshot. The audit report and the terminal screens are for people and may change. The records that a seed generates may change between versions. CI tests Ubuntu with its GnuCOBOL package and macOS with the one of Homebrew. On Windows, use WSL. CI tests it there with Ubuntu 24.04. Only one program may use the database at a time.

## Important modeling assumptions

- The fixed-width record format is a project interoperability convention, not an external aerospace standard.
- The indexed database is authoritative after initialization; bootstrap text is not automatically synchronized with later live-state changes.
- Tactical actions and internal physics calculations are simplified demonstration logic.
- Sibling projects must communicate through the explicit import/snapshot workflow rather than mutating internal state files.
- Generated tactical assets and combat outcomes are synthetic scenario data.
- SPARTAN is a legacy-systems/aerospace prototype, not operational command-and-control or flight software.
