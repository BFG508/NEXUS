<p><img src="brand/logo.svg" alt="HERMES logo" width="96"></p>

# HERMES

**Heterogeneous Execution & Runtime Manager for Ecosystem Simulations**

HERMES is the generic orchestration layer used by NEXUS to execute heterogeneous simulation workflows as explicit dependency graphs. It coordinates external programs while preserving execution order, seeds, provenance, logs, declared artifacts, checksums, and failure state.

HERMES contains **no scientific model of its own**. It does not know how ASTRA generates a stellar system, how EDEN evolves agents, or how LEVI propagates an orbit. Those concerns remain inside their respective projects. NEXUS-specific commands and adapters live at repository level under `integration/` and are supplied to HERMES through scenario files.

## Core capabilities

HERMES implements:

- Scenario v1 loading from JSON or a constrained YAML subset.
- Structural and semantic scenario validation.
- Directed acyclic graph construction and deterministic topological planning.
- Sequential dependency-aware execution of arbitrary local processes.
- Per-step timeouts and process exit-code capture.
- Explicit environment overrides without serializing the caller's full environment.
- Failure propagation: a failed step blocks the steps that depend on it, directly or not. Independent steps still run.
- Runtime variable expansion for portable scenarios.
- Structured stdout/stderr logs for every step.
- JSONL telemetry for run and step lifecycle events.
- Declared artifact verification, size recording, and SHA-256 hashing.
- Run manifests with scenario provenance, effective seed, platform information, Git provenance when available, and individual step results.
- A deterministic run fingerprint distinct from the unique run identifier.
- CLI commands for validation, planning, execution, and inspection.

Step timing begins when HERMES attempts a step, before variable expansion and log/artifact-directory preparation. If preparation fails before launching a process, the step records `failed`, start/finish timestamps and an error, with no process exit code. Its telemetry still records `running` followed by `failed`.

## Architecture

```text
Scenario file
     |
     v
 Parser + validation
     |
     v
 Dependency graph
     |
     v
 Deterministic plan
     |
     v
 Local process runner
     |
     +----> stdout/stderr logs
     +----> telemetry.jsonl
     +----> declared artifacts + SHA-256
     |
     v
 manifest.json
```

The implementation deliberately keeps the orchestration engine independent from project adapters:

```text
HERMES standalone project
    generic scenario + process runtime
              |
              v
NEXUS/integration/
    project-specific commands/contracts
              |
              v
ASTRA / GAIA / ETHOS / EDEN / SCALE / SPARTAN / BEAM / LEVI / ...
```

## Repository structure

```text
HERMES/
├── README.md, CHANGELOG.md, VERSION
├── go.mod
├── brand/logo.svg
├── src/                        Each test is next to its code
│   ├── hermes/                 Command line
│   ├── scenario/               Scenario v1: parser, validation and order of the steps
│   ├── runner/                 Execution of the steps and their processes
│   └── journal/                What a run leaves: manifest, telemetry, hashes, provenance
└── examples/                   Scenarios that need no other project
```

## Scenario v1

HERMES accepts JSON and a deliberately constrained YAML subset. The YAML reader supports the structures needed by Scenario v1 rather than attempting to be a general YAML implementation. Unsupported YAML syntax is rejected with a line-numbered error instead of being guessed.

A scenario contains a version, name, seed, optional working directory, and named steps:

```yaml
version: 1
name: minimal-demo
seed: 42
working_directory: .

steps:
  prepare:
    command: sh
    args:
      - -c
      - printf 'hello\\n' > "${STEP_ARTIFACT_DIR}/message.txt"
    timeout_seconds: 10
    artifacts:
      - ${STEP_ARTIFACT_DIR}/message.txt

  consume:
    command: sh
    depends_on:
      - prepare
    args:
      - -c
      - cat "${RUN_DIR}/artifacts/prepare/message.txt"
    timeout_seconds: 10
```

### Scenario fields

A scenario is a JSON object, or a YAML document that uses only the syntax described below. A `.json` extension or a first character `{` selects JSON.

| Field | Type | Required | Meaning |
| --- | --- | --- | --- |
| `version` | integer | yes | Always 1 |
| `name` | text | yes | Name of the scenario |
| `seed` | 64-bit signed integer | no, 0 | Seed given to the steps as `${SEED}` |
| `working_directory` | text | no, the directory of the scenario | Directory where the steps run. A relative path starts at the scenario |
| `steps` | map of steps | yes, at least one | The key is the name of the step |

| Step field | Type | Required | Meaning |
| --- | --- | --- | --- |
| `command` | text | yes | Program to run. It is not passed to a shell |
| `args` | list of text | no | Arguments |
| `depends_on` | list of step names | no | Steps that must succeed first |
| `timeout_seconds` | integer, 0 or more | no | Time limit. 0 means no limit |
| `env` | map of text | no | Variables added to the environment of HERMES |
| `artifacts` | list of paths | no | Files that must exist when the step ends. A relative path starts at the working directory |

Step names use letters, digits, `.`, `_` and `-`, and cannot be `.` or `..`. Dependencies cannot repeat, be unknown or form a cycle. Unknown and repeated fields are errors.

`command`, `args`, `env` and `artifacts` expand `${NAME}`. The names that HERMES defines are in the table of variables below. `working_directory` can use `${SCENARIO_DIR}` and `${SEED}`. Any other name comes from the environment, and an unknown name fails the step, or the whole run for `working_directory`.

Steps run one at a time. Among the steps that are ready, the order is alphabetical.

#### YAML subset

- Indentation is exactly 0, 2, 4 or 6 spaces. Tabs are errors.
- Lists are blocks of `- value` or one line `[a, "b, c"]`. An item cannot be empty. JSON accepts empty arguments.
- Values are plain, single-quoted or double-quoted. Double quotes use the escapes of Go and JSON.
- A `#` at the start of a line or after a space begins a comment.
- Block text (`|`, `>`), anchors, aliases, tags and inline maps are errors. Quote a value that starts with one of their characters.

### Supported runtime variables

HERMES expands only explicit `${NAME}` placeholders. Available built-ins are:

| Variable | Meaning |
|---|---|
| `${SCENARIO_DIR}` | Directory containing the scenario file |
| `${WORKING_DIR}` | Resolved scenario working directory |
| `${RUN_DIR}` | Current run directory |
| `${RUN_ID}` | Unique current run identifier |
| `${SEED}` | Effective run seed |
| `${STEP}` | Current step name |
| `${STEP_ARTIFACT_DIR}` | `RUN_DIR/artifacts/<step>` |

Other `${NAME}` values are resolved from the process environment. Unknown variables are errors.

## Run directory

A successful or failed run is preserved as:

```text
<runs-dir>/
└── <run-id>/
    ├── manifest.json
    ├── telemetry.jsonl
    ├── logs/
    │   ├── prepare.stdout.log
    │   ├── prepare.stderr.log
    │   └── ...
    └── artifacts/
        ├── prepare/
        ├── consume/
        └── ...
```

Declared artifacts are not silently invented or copied from arbitrary locations. HERMES verifies that each declared path exists after the step, records its absolute path, size, and SHA-256 digest, and fails the step if a required declared artifact is missing.

## Run manifest v1

`manifest.json` has the schema name `hermes.run_manifest.v1`. HERMES replaces the file atomically after every step, so a reader never sees half a document. Times are RFC 3339 in UTC. Hashes are SHA-256 in lowercase hexadecimal. Paths are absolute.

| Field | Meaning |
| --- | --- |
| `schema` | `hermes.run_manifest.v1` |
| `hermes_version` | Version that wrote the file |
| `run_id` | Name of the run and of its directory |
| `run_fingerprint` | SHA-256 of `<scenario sha256>:<seed>`. Equal for runs of the same scenario and seed |
| `status` | `running`, `succeeded` or `failed` |
| `scenario` | `name`, `path`, `sha256` and the effective `seed` |
| `working_directory` | Directory where the steps ran |
| `runtime` | `go_version`, `os`, `arch` and, inside a Git checkout, `git_commit` and `git_dirty` |
| `started_at`, `finished_at` | `finished_at` is absent while the run is active |
| `telemetry_path` | Path of `telemetry.jsonl` |
| `steps` | One record per step, in execution order |

| Step field | Present | Meaning |
| --- | --- | --- |
| `name` | always | Name of the step |
| `status` | always | `pending`, `running`, `succeeded`, `failed` or `blocked` |
| `depends_on` | if any | Direct dependencies |
| `command`, `args`, `environment_overrides` | once prepared | Values after expansion |
| `started_at`, `finished_at` | if attempted | Includes the preparation before the process starts |
| `duration_ms` | if not 0 | Whole milliseconds between both times |
| `exit_code` | if the process started | Exit code of the process |
| `timed_out` | if true | The time limit ended the step |
| `stdout_log`, `stderr_log` | once prepared | Paths of the logs |
| `artifacts` | if declared | `path`, `size_bytes` and `sha256` of each file |
| `error` | if failed or blocked | Explanation for a person. Its text may change |

The manifest stores expanded arguments and the values of `env`. Do not put secrets in either: leave them in the environment of HERMES, which the manifest does not record.

`telemetry.jsonl` has one JSON object per line with `timestamp`, `run_id`, `state` and, when they apply, `step` and `message`.

## Reproducibility model

HERMES distinguishes between:

- **run ID**: unique identifier for one concrete execution;
- **run fingerprint**: deterministic SHA-256-derived identifier based on the scenario content hash and effective seed.

Repeated runs of the same scenario and seed therefore receive different run IDs but the same fingerprint. The manifest also records:

- scenario SHA-256;
- effective seed;
- HERMES version;
- Go version and operating platform;
- working directory;
- Git commit and dirty state when the working directory belongs to a Git checkout;
- expanded command and arguments for each step;
- timestamps, duration, exit code, logs, artifacts, and errors.

This metadata supports reproduction; it does not guarantee bit-for-bit determinism in the external programs being executed.

## CLI

Build and test:

```bash
go test ./...
go build ./src/hermes
```

Show the version:

```bash
go run ./src/hermes version
```

Validate a scenario:

```bash
go run ./src/hermes validate examples/minimal.yaml
```

Show the execution plan without running anything:

```bash
go run ./src/hermes plan examples/minimal.yaml
```

Execute a scenario:

```bash
go run ./src/hermes run --runs-dir .hermes/runs examples/minimal.yaml
```

Override the scenario seed:

```bash
go run ./src/hermes run --seed 1234 examples/minimal.yaml
```

Use a deterministic test/run name when needed:

```bash
go run ./src/hermes run --run-id engineering-case-001 examples/minimal.yaml
```

Inspect either a run directory or its manifest directly:

```bash
go run ./src/hermes inspect .hermes/runs/<run-id>
go run ./src/hermes inspect .hermes/runs/<run-id>/manifest.json
```

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | The command succeeded |
| 1 | The scenario is invalid, the run failed or a file could not be read |
| 2 | The command line is wrong |

The text that the commands print is for people. Programs should read the manifest.

## NEXUS integration

The NEXUS repository contains a repository-level smoke scenario at:

```text
integration/scenarios/hermes_v0.1_smoke.yaml
```

It exercises a real adapter chain:

```text
SCALE stochastic event
        |
        v
SPARTAN tactical-state update
        |
        v
BEAM communication-state evaluation
        |
        v
LEVI trajectory-request construction
```

HERMES itself contains none of those adapters. This preserves standalone release isolation.

## Failure semantics

HERMES uses deterministic sequential execution. When a step fails because of a non-zero exit code, timeout, variable error, or missing declared artifact:

1. the failing step is recorded as `failed`;
2. the run is recorded as `failed`;
3. the steps that depend on it, directly or not, are recorded as `blocked`, and the rest still run;
4. logs, telemetry, and the manifest are still finalized;
5. the CLI exits non-zero.

Ctrl+C and SIGTERM stop the running step. The steps that have not run are recorded as `blocked`, and the logs, telemetry and manifest are finalized too. On Unix a timeout or a signal stops the whole process tree of the step. On Windows it stops only the direct child.

## Security boundary

A HERMES scenario is executable configuration. `command` and `args` launch local processes with the current user's permissions. HERMES does **not** sandbox processes, enforce resource quotas, isolate containers, or authenticate scenario authors. Only run trusted scenarios.

## Stability

HERMES 1.x keeps the Scenario v1 and run manifest v1 formats, the commands and the exit codes stable:

- A scenario that is valid in 1.0 stays valid, with the same meaning, in every 1.x release.
- A 1.x release may add optional fields to a scenario or to a manifest. It never removes, renames or changes the type of a field. Readers of a manifest must ignore fields that they do not know.
- Any other change needs a new format version, `version: 2` or `hermes.run_manifest.v2`, and a new major release.
- The Go packages are not an interface.

CI runs the whole suite on Linux, Windows and macOS with the latest Go, and on Linux with Go 1.22. On Windows, a timeout or a signal stops only the direct child.

Concurrent branches, resumable runs, retries and remote execution are not part of 1.0.

## Limitations

HERMES is a local engineering orchestrator, not a workflow-security boundary or distributed scheduler. It does not validate the scientific meaning of project outputs. NEXUS JSON contracts and cross-domain policies remain the responsibility of the repository-level integration layer.
