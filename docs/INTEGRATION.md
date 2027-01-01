# NEXUS integration

`integration/` connects the projects. Its code lives outside their folders, so a release has only its project.

## Layout

| Path | Contents |
|---|---|
| `src/` | `nexus-adapters`, the program that validates contracts and translates formats |
| `adapters/` | Two scripts that need the runtime of a project: Julia for ASTRA and R for GAIA |
| `contracts/` | JSON Schema of each versioned contract |
| `policies/` | How a value of one project becomes a value of another |
| `fixtures/` | Small inputs for the tests |
| `scenarios/` | Chains of programs for HERMES |
| `tests/` | Tests of the adapters, the contracts and the pairs |

## Any pair of projects

`link` moves values from the output of one project to the input of another. It needs no other project:

```bash
cargo run --quiet --manifest-path integration/Cargo.toml -- link POLICY INPUT OUTPUT [--seed N]
```

It prints every value that it moved, and marks the ones that a limit changed. There is one example policy for each of the 36 pairs, `integration/policies/link_FROM_TO.example.json`:

```json
{
  "policy_id": "nexus.link.scale_beam.example.v1",
  "description": "The first roll is the pointing error in tenths of a degree. This is a scenario choice, not a scientific relation.",
  "from": "SCALE",
  "to": "BEAM",
  "template": {"frequency_hz": 1e9, "cases": [{"target_deg": 90.0, "realized_angle_deg": 90.0}]},
  "values": [
    {"source": "/rolls/0/total", "scale": 0.1, "offset": 90, "minimum": 80, "maximum": 100,
     "target": "/cases/0/realized_angle_deg", "units": "points to degrees from the array axis"}
  ]
}
```

| Field | Meaning |
|---|---|
| `template` | Complete input for the target project. `link` only replaces the numbers that `values` names |
| `source`, `target` | JSON pointers. `*` in the source takes every item of a list |
| `reduce` | With `*`: `count`, `mean`, `sum`, `minimum` or `maximum`. Null values are skipped |
| `scale`, `offset` | The result is `source * scale + offset`. They are 1 and 0 if absent |
| `minimum`, `maximum` | Required limits of the result |
| `round` | `true` writes the nearest integer |
| `units` | What the numbers mean on each side, for the reader |

An unknown field, a value that is missing in the source and a target that is not in the template are errors.

| Project | Output that `link` reads | Input that `link` writes |
|---|---|---|
| AEGIS | `aegis analyze --output` | JSON case for `aegis analyze` |
| ASTRA | `stellar_system.v1` from `astra_to_nexus.jl` | Request for `astra_to_nexus.jl`: seed, star mass and number of planets |
| BEAM | Answer of `python -m beam` | Request for `python -m beam` |
| EDEN | Metrics CSV. The last row counts | TOML for `run_configured.jl` |
| ETHOS | Results folder, with the groups in `comparison`, or `semantic_culture_profile.v1` | None. ETHOS reads texts |
| GAIA | `habitability.v1` from `gaia_export_habitability.R` | Catalog CSV for `process_data.R` |
| LEVI | Result of `solveTransfer` with the status `ok` | Request for `solveTransfer` |
| SCALE | `scale.rolls.v1` from `scale roll` | The arguments of `scale roll`, in one line |
| SPARTAN | Snapshot of `spartan_snapshot_tool` | Queue for `spartan_import_tool` |

HERMES connects with each of them by running its program. For ATLAS, `record` copies the output of one project to a new run folder and writes its `hermes.run_manifest.v1`:

```bash
cargo run --quiet --manifest-path integration/Cargo.toml -- record BEAM /tmp/runs/gains gains.json
swift run --package-path ATLAS atlas artifacts --verify /tmp/runs/gains
```

The only step of that run is the copy. The record gives `none` as the version of HERMES, because HERMES took no part.

## Contracts

Some pairs have a more detailed path, with a versioned contract that keeps lists and names:

```text
ASTRA -> stellar_system.v1 -> GAIA -> habitability.v1
ETHOS -> semantic_culture_profile.v1 -> policy -> eden_initialization.v1 -> EDEN -> society_state.v1
SCALE -> policy -> stochastic_event.v1 -> SPARTAN -> tactical_state.v1 -> BEAM -> communication_state.v1
SPARTAN, BEAM or both -> policy -> AEGIS
ASTRA, and BEAM if the scenario has a link -> trajectory_request.v1 -> policy -> LEVI
```

Every command validates what it reads and what it writes against `integration/contracts/`. The schemas check nested types and ranges.

| Command | Input | Output |
|---|---|---|
| `validate` | Any contract | Exit code |
| `stellar-to-gaia-csv` | `stellar_system.v1` | Catalog for the GAIA pipeline |
| `ethos-export-profile` | ETHOS results folder | `semantic_culture_profile.v1` |
| `ethos-to-eden` | Profile and mapping policy | `eden_initialization.v1` |
| `eden-initialization-to-config` | `eden_initialization.v1` | TOML for `run_configured.jl`, with the genome centers |
| `eden-export-state` | EDEN metrics | `society_state.v1` |
| `spartan-snapshot` | SPARTAN snapshot, optional pointing policy | `tactical_state.v1` |
| `scale-rolls-to-event` | `scale.rolls.v1` and an event policy | `stochastic_event.v1` |
| `apply-scale-event` | `tactical_state.v1` and `stochastic_event.v1` | `tactical_state.v1` |
| `tactical-to-spartan-import` | `tactical_state.v1` | Queue for `spartan_import_tool` |
| `beam-from-tactical` | `tactical_state.v1` | `communication_state.v1`, computed by `python -m beam` |
| `build-aegis-case` | Policy, with `--tactical`, `--communication` or both | TOML for AEGIS |
| `build-levi-request` | `stellar_system.v1`, with an optional `--communication` | `trajectory_request.v1` |
| `levi-transfer-request` | `trajectory_request.v1` and geometry policy | `levi.transfer_request.v1` for `solveTransfer` |

What the policies decide:

- SCALE returns numbers without a meaning. `scale_event.example.json` names the roll behind each change, and `scale_event_all.example.json` does it for every asset.
- ASTRA gives no orientation, date or planet positions. `levi_geometry.example.json` sets them.
- A SPARTAN snapshot has no antenna angles. `spartan_pointing.example.json` gives them through `--pointing`. Without them `beam-from-tactical` fails instead of assuming a perfect aim.
- Integrity and link status are not failure rates. `aegis_from_nexus.example.json` gives the relation. Without tactical state every link counts as an intact asset, and without communication state the links change nothing.
- A change in the meaning of a word is not a moral trait. `ethos_to_eden.example.json` is an invented relation.

An adapter changes formats and applies policies. It never computes what a project owns.

The two scripts with their own runtime are `integration/adapters/astra_to_nexus.jl SEED OUTPUT`, which also takes a JSON request in place of the seed, and `integration/adapters/gaia_export_habitability.R CLEAN_CSV OUTPUT [STELLAR_SYSTEM]`. Start the R one from `GAIA/`.

## Scenarios

| Scenario | Chain | Needs |
|---|---|---|
| `hermes_v0.1_smoke.yaml` | A SCALE event fixture, SPARTAN state, BEAM, AEGIS and a LEVI request | Python, Rust |
| `native_events.yaml` | SPARTAN database, SCALE rolls, SPARTAN import, BEAM, AEGIS | JDK and sbt, GnuCOBOL, Python, Rust |
| `native_models.yaml` | ASTRA to GAIA, and ETHOS to EDEN | Julia 1.10, R, Rust |
| `native_chain.yaml` | Every project | All of the above and MATLAB |

Install the dependencies of the projects first. `--seed` changes the seed of every random program in the native scenarios:

```bash
go -C HERMES run ./src/hermes run --runs-dir /tmp/runs --run-id chain --seed 7 ../integration/scenarios/native_chain.yaml
```

If a program fails, HERMES blocks the steps that need it and finishes the others.

## Tests

The normal tests need Python 3.9 for BEAM:

```bash
cargo test --manifest-path integration/Cargo.toml
```

Another test runs the real program on both sides of the 36 pairs, and ATLAS on nine records. It needs every runtime and the path of the ATLAS program:

```bash
NEXUS_ATLAS=$PWD/ATLAS/.build/debug/atlas \
  cargo test --manifest-path integration/Cargo.toml --test native_pairs -- --ignored --nocapture
```

These tests show that the programs exchange data. They do not validate the science of a chain.
