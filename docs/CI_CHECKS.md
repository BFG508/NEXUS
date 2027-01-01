# CI audit and checks before commits

First audit: 2026-10-23 at `4001725`. Updated on 2027-01-01 for the Rust tools.
This is an inventory of existing checks and a workflow for future work, not a
claim that all native suites were re-executed during this documentation audit.

## Editor and execution access

`github.vscode-github-actions` 0.32.3 is installed locally. Its installed README
documents workflow/Actions-expression validation, run history and failure logs.
That validation does not execute the scientific programs or recreate a runner.
No connected document-control session was available during this audit; workflow
files and GitHub CLI were used directly. Do not claim to have inspected an editor
Problems panel without access to it.

GitHub runs cannot validate an unpushed local change. Before a commit, inspect
the YAML and run its relevant commands locally. After a push, GitHub supplies
the independent clean-runner verification.

## Current workflow inventory

Every workflow has read-only permissions and a time limit. Commands below run from the repository root unless a directory is specified.
Read the actual YAML before each change; this table is a snapshot.

| Workflow | Environment/setup | Existing execution |
|---|---|---|
| `aegis.yml` | Ubuntu; stable Rust, rustfmt, Clippy | `cargo fmt -- --check`; `cargo clippy --locked --all-targets -- -D warnings`; `cargo test --locked`; validate both example formats; analyze TOML; compile the Monte Carlo benchmark. Every command selects `AEGIS/Cargo.toml`. |
| `astra.yml` | Ubuntu; Julia 1.10; `GKSwstype=100` | `julia --project=ASTRA -e 'using Pkg; Pkg.instantiate(); Pkg.test()'`. |
| `atlas.yml` | Ubuntu; `swift:6.0.3` container | `swift test --package-path ATLAS`; `swift build`; parse all `ATLAS/Sources/ATLASApp/*.swift` with `swiftc -frontend -parse`; validate, inspect and reconstruct preview timeline with the CLI. |
| `beam.yml` | Ubuntu; Python 3.13; both BEAM requirements files | In `BEAM/`: `pytest -q`. Include dependency installation when reproducing a fresh environment. |
| `eden.yml` | Ubuntu; Julia 1.10; `GKSwstype=100`, `JULIA_PKG_PRECOMPILE_AUTO=0` | `julia --project=EDEN -e 'using Pkg; Pkg.instantiate(); Pkg.test(; julia_args=["--compiled-modules=no"])'`. |
| `ethos.yml` | Ubuntu; Julia 1.10 | Instantiate/package tests; `julia --project=ETHOS ETHOS/scripts/run_pipeline.jl ETHOS/config/pipeline_test.toml`. |
| `gaia.yml` | Ubuntu; R 4.3.3; checkout with LFS; restore `renv.lock` | In `GAIA/`: `Rscript scripts/process_data.R`; `Rscript tests/testthat.R`. Includes dashboard server/model regressions. |
| `hermes.yml` | Ubuntu; Go 1.22.x | In `HERMES/`: `gofmt -l .`; `go vet ./...`, also for Windows; `go test -race ./...`; validate the NEXUS scenario. |
| `levi.yml` | Ubuntu; MATLAB Actions | MATLAB: `addpath('LEVI/func'); results = runtests('LEVI/tests'); assertSuccess(results)`. Installation is distinct from passing tests. |
| `scale.yml` | Ubuntu; Temurin JDK 17 and sbt | In `SCALE/`: `sbt test`. |
| `spartan.yml` | Ubuntu; Python 3.13/pytest; GnuCOBOL | In `SPARTAN/`: compile core, audit, import and snapshot programs with `cobc -x -free`; `pytest -q`. COBOL subprocess regression requires `cobc`, otherwise it skips. |
| `repository.yml` | Ubuntu; stable Rust, rustfmt, Clippy. Runs on every push. | For `scripts/Cargo.toml`: `cargo fmt -- --check`; `cargo clippy --locked --all-targets -- -D warnings`; `cargo test --locked`; `cargo run -- preflight`. |
| `integration.yml`, `contracts` | Ubuntu; checkout with LFS; stable Rust, Go 1.22.x, Python 3.13 for BEAM | For `integration/Cargo.toml`: fmt, Clippy and tests; the HERMES smoke scenario and its inspection; `nexus-tools package all` and `check-isolation`. |
| `integration.yml`, `atlas-hermes` | Ubuntu; Swift 6.0.3 container; Go 1.22.x; stable Rust | Trust the exact checkout path for Git VCS metadata; build HERMES and ATLAS; run `nexus-tools check-hermes-atlas` against both executables. |

## How to choose checks before a commit

1. Inspect unstaged and staged changes, plus new files. Determine the owning
   projects, workflows and every producer/consumer whose contract changes.
2. Inspect recent relevant runs using the installed extension or:

   ```bash
   gh run list --repo BFG508/NEXUS --branch main --limit 30
   gh run view RUN_ID --repo BFG508/NEXUS --log-failed
   ```

   Check the run's commit and inputs. A failure later fixed by a newer run is
   historical; an old success is not proof for changed inputs.
3. Review triggers, path filters, runner/container, action inputs, toolchain
   versions, shell, working directory, environment, LFS and external inputs.
   Review the workflow changes themselves before running their commands.
4. Run affected native suites and smoke commands. Use a clean temporary
   checkout/environment when testing setup or packaging. Materialize LFS data;
   `git archive` alone retains LFS pointers and is not an equivalent data setup.
   Keep generated outputs and caches in ignored paths or temporary directories.
5. For adapters/contracts, run native checks for the changed producer/consumer
   and integration checks. For HERMES/ATLAS changes, also run their joint CLI
   check. For release tooling, run packager tests and isolated archive checks.
6. Run repository preflight where structural checks apply, `git diff --check`,
   and inspect the staged diff. Verify there are no `.awx`, `.aws`, `.agentws`,
   `.agents`, `.codex` or similar local directories, nor LFS pointer stand-ins
   where a test or archive expects CSV data.
7. Record commands, versions, results, skips and remaining limits. A missing
   runtime/dependency must be resolved through real supported execution before
   a normal push of affected code. Do not substitute a fake passing test.
8. Only commit/push when requested. Review the resulting GitHub checks, and
   publish only after relevant checks pass. A failed run requires diagnosis;
   rerun only when the failure is understood or a genuine transient is identified.

Documentation-only changes need link/consistency/format checks, not every
scientific runtime. Repeat tests after source changes only where behavior or
inputs changed.

## Findings to address in stabilization

| Finding | Evidence and required follow-up |
|---|---|
| Full runtime integration is missing | Current smoke uses a SCALE event fixture, a Rust tactical transformation and real BEAM core, runs AEGIS, then builds a LEVI request. It does not execute the Scala event producer, COBOL persistence or MATLAB trajectory solver. |
| Earlier scientific stages are not exercised end to end | ASTRA/GAIA and ETHOS/EDEN bridges exist, but the central job does not install Julia or R and execute those producer/consumer pipelines. EDEN society output has no society-to-SCALE adapter here. |
| Packaging verification is narrower than runtime isolation | The ZIP checker rejects selected path components and enforces a single root; it is not a runtime test. The packager only takes files that Git tracks and rejects LFS pointers. |
| GUI evidence is limited | ATLAS Core/CLI compile on Linux; SwiftUI sources receive parsing only. GUI rendering, SDK type checking and launch are unverified. |
| Numerical/reproducibility gates are not unified | Define per-model analytic references, tolerances, seeds and supported input domains; preserve ETHOS's existing stable contract. |
