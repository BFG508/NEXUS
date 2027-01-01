# NEXUS integration

This directory contains the versioned contracts and adapters that connect the independent NEXUS projects. Integration code deliberately lives outside the project directories so standalone releases contain only the project being released.

## Contract architecture

```text
ASTRA -> stellar_system.v1 -> GAIA
ETHOS -> semantic_culture_profile.v1 -> explicit policy -> EDEN
EDEN -> society_state.v1 -> downstream scenario/event layer
SCALE -> stochastic_event.v1 -> SPARTAN
SPARTAN -> tactical_state.v1 -> BEAM
BEAM -> communication_state.v1 -> LEVI
SPARTAN + BEAM -> explicit reliability policy -> AEGIS
ASTRA -------------------------------------------> LEVI
```

The contracts are intentionally small JSON interfaces. Adapters may translate formats, but they must not silently reimplement another project's scientific model. The ETHOS-to-EDEN adapter is especially explicit: semantic measurements are not interpreted as moral traits unless a separate, inspectable scenario policy performs that mapping.

## Layout

```text
integration/
├── src/            `nexus-adapters`: contract validation and format translators
├── adapters/       Bridges that must run inside a project runtime (Julia, R)
├── contracts/      Versioned JSON Schema documents
├── fixtures/       Small deterministic CI fixtures
├── policies/       Explicit cross-domain scenario mappings
├── scenarios/      Repository-level orchestration scenarios (HERMES)
├── tests/          Contract and end-to-end integration tests
├── Cargo.toml
└── Cargo.lock
```

## Commands

Build and run the adapters with stable Rust 1.80 or later. Without arguments the program lists its commands:

```bash
cargo run --quiet --manifest-path integration/Cargo.toml -- validate integration/fixtures/tactical_state.json
```

Every command validates what it reads and what it writes against the schemas in `contracts/`. The schemas check nested types and ranges.

| Command | Input | Output |
|---|---|---|
| `validate` | Any contract | Exit code |
| `stellar-to-gaia-csv` | `stellar_system.v1` | CSV for the GAIA pipeline |
| `ethos-export-profile` | ETHOS results directory | `semantic_culture_profile.v1` |
| `ethos-to-eden` | Profile and mapping policy | `eden_initialization.v1` |
| `eden-initialization-to-config` | `eden_initialization.v1` | TOML for `run_configured.jl`, with the genome centers |
| `eden-export-state` | EDEN metrics | `society_state.v1` |
| `spartan-snapshot` | SPARTAN snapshot, optional pointing policy | `tactical_state.v1` |
| `apply-scale-event` | `tactical_state.v1` and `stochastic_event.v1` | `tactical_state.v1` |
| `beam-from-tactical` | `tactical_state.v1` | `communication_state.v1`, computed by `python -m beam` |
| `build-aegis-case` | Tactical state, communication state and policy | TOML for AEGIS |
| `build-levi-request` | Stellar system and communication state | `trajectory_request.v1` |

A SPARTAN snapshot has no antenna angles. Pass them with `--pointing` (see `policies/spartan_pointing.example.json`). BEAM needs them, and without them `beam-from-tactical` fails instead of assuming a perfect aim.

## Validation

Run the integration tests from the repository root. They need Python 3.10 or later for BEAM:

```bash
cargo test --manifest-path integration/Cargo.toml
```

Individual project CI remains responsible for validating the scientific implementation of that project. The integration suite validates interface compatibility and cross-project data flow.

## HERMES smoke scenario

`scenarios/hermes_v0.1_smoke.yaml` validates the orchestration boundary without moving NEXUS-specific logic into HERMES. From the repository root:

```bash
(cd HERMES && go run ./cmd/hermes validate ../integration/scenarios/hermes_v0.1_smoke.yaml)
(cd HERMES && go run ./cmd/hermes run --runs-dir /tmp/nexus-hermes --run-id smoke ../integration/scenarios/hermes_v0.1_smoke.yaml)
```

The scenario applies a SCALE event to SPARTAN state, evaluates BEAM communication state, builds an AEGIS reliability case through an explicit policy, runs AEGIS, and builds a LEVI trajectory request. The outputs are recorded as HERMES-declared artifacts with hashes and run provenance.


## AEGIS integration boundary

`build-aegis-case` translates NEXUS tactical and communication state into a standalone AEGIS configuration only when an explicit policy is supplied. The example policy is `policies/aegis_from_nexus.example.json`.

This boundary is intentionally explicit: tactical integrity and communication state are not physically identical to reliability parameters. The adapter applies scenario assumptions from the policy; AEGIS itself remains domain-agnostic.

## ATLAS compatibility boundary

ATLAS consumes the HERMES `hermes.run_manifest.v1` execution/provenance record directly. This is not a scientific cross-domain mapping: ATLAS reads lifecycle metadata, timestamps, dependencies, logs, and declared artifacts. The native ATLAS CI validates a deterministic HERMES-format fixture, and the integration workflow runs both executables together on Linux.

NEXUS-specific interpretation of scientific artifact payloads remains outside the standalone ATLAS project.
