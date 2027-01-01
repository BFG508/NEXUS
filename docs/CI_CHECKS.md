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

Every workflow has read-only permissions and a time limit. Besides pushes and pull requests, it can be started by hand from the Actions tab or with `gh workflow run FILE`. Commands below run from the repository root unless a directory is specified.
The Linux jobs use `ubuntu-24.04` instead of `ubuntu-latest`, because Ubuntu 26.04 has no Python 3.9 and MATLAB R2021b and R2024a do not support it.
Read the actual YAML before each change; this table is a snapshot.

| Workflow | Environment/setup | Existing execution |
|---|---|---|
| `aegis.yml` | Ubuntu, Windows, macOS with stable Rust; Ubuntu with Rust 1.80; rustfmt, Clippy | `cargo fmt -- --check`; `cargo clippy --locked --all-targets -- -D warnings`; `cargo test --locked`; validate both example formats; analyze TOML; compile the Monte Carlo benchmark. Every command selects `AEGIS/Cargo.toml`. |
| `astra.yml` | Ubuntu, Windows, macOS with Julia 1; Ubuntu with Julia 1.10; `GKSwstype=100` | Instantiate, then `Pkg.test()`. A warning in the output fails the job. |
| `atlas.yml` | `swift:5.9`, `swift:6.0.3` and `swift:6.1` containers; macOS for the app | `swift test` and `swift build` with `-Xswiftc -warnings-as-errors`; parse all `ATLAS/src/app/*.swift` with `swiftc -frontend -parse`; validate, inspect and reconstruct preview timeline with the CLI. The `macos` job draws every section of the app, opens it, and uploads the pictures as `atlas-app`. |
| `beam.yml` | Ubuntu, Windows, macOS with Python 3.14; Ubuntu with Python 3.9 | In `BEAM/`: install `.[notebook,dev]`; `pytest -q`; execute the notebook. |
| `eden.yml` | Ubuntu, Windows, macOS with Julia 1; Ubuntu with Julia 1.10 | Instantiate, then `Pkg.test()`. A warning in the output fails the job. |
| `ethos.yml` | Ubuntu, Windows, macOS with Julia 1; Ubuntu with Julia 1.10 | Instantiate, `Pkg.test()` and `run_pipeline.jl` with `config/pipeline_test.toml`. A warning in the output fails the job. |
| `gaia.yml` | Ubuntu, Windows, macOS; R 4.3.3; checkout with LFS; restore `renv.lock` | In `GAIA/`: `scripts/process_data.R` with `options(warn = 2)`; `Rscript tests/run_tests.R`, which fails on warnings. Includes dashboard server/model regressions. The `browsers` job runs `tests/browser.R` in Chrome, Firefox, Edge, Safari and an iPhone simulator, and uploads the screenshots. |
| `hermes.yml` | Ubuntu, Windows, macOS with stable Go; Ubuntu with Go 1.22.x | In `HERMES/`: `gofmt -l .`; `go vet ./...`; `go test -race ./...`; validate the NEXUS scenario. |
| `levi.yml` | Ubuntu, Windows, macOS with MATLAB R2024a; Ubuntu with R2021b and the latest | `addpath('LEVI/src'); results = runtests('LEVI/tests'); assertSuccess(results)`. Installation is distinct from passing tests. |
| `scale.yml` | Ubuntu, Windows, macOS with Temurin 21; Ubuntu with Temurin 11; sbt | In `SCALE/`: `sbt test`, with `-Xlint -Werror`. |
| `spartan.yml` | Ubuntu and macOS with stable Rust; Ubuntu with Rust 1.74; rustfmt, Clippy; GnuCOBOL | In `SPARTAN/`: fmt, Clippy and `cargo test`, which compiles the five COBOL programs with `-Wall -Werror` and runs them. The `wsl` job does the same on Windows with Ubuntu 24.04 inside WSL. |
| `repository.yml` | Ubuntu, Windows, macOS with stable Rust; Ubuntu with Rust 1.80; rustfmt, Clippy. Runs on every push. | For `scripts/Cargo.toml`: `cargo fmt -- --check`; `cargo clippy --locked --all-targets -- -D warnings`; `cargo test --locked`; `cargo run -- preflight`. |
| `integration.yml`, `contracts` | Ubuntu; checkout with LFS; stable Rust, Go 1.22.x, Python 3.13 for BEAM | For `integration/Cargo.toml`: fmt, Clippy and tests; the HERMES smoke scenario and its inspection; `nexus-tools package all` and `check-isolation`. |
| `integration.yml`, `other-systems` | Windows and macOS; stable Rust, Python 3.13 | `cargo test` for `integration/Cargo.toml`. |
| `integration.yml`, `native-events` | Ubuntu; JDK 17 and sbt, GnuCOBOL, Python 3.13, Go, Rust | HERMES runs `integration/scenarios/native_events.yaml`. |
| `integration.yml`, `native-chain` | Ubuntu; every runtime, MATLAB Actions included; the ATLAS program that `atlas-hermes` built | HERMES runs `native_models.yaml` and `native_chain.yaml`, and ATLAS verifies the second run. Then `cargo test --test native_pairs -- --ignored` links 36 pairs of projects and runs the program of each target. GitHub only has a MATLAB license for the session of the official action, so that session runs the commands of LEVI. |
| `integration.yml`, `atlas-hermes` | Ubuntu; Swift 6.0.3 container; Go 1.22.x; stable Rust | Trust the exact checkout path for Git VCS metadata; build HERMES and ATLAS; run `nexus-tools check-hermes-atlas` against both executables. |

The projects run on Linux, Windows and macOS with a current version of their language, and on Linux with the oldest one they support. SPARTAN runs on Windows inside WSL, and ATLAS has one for macOS that compiles the app. `integration.yml`, `other-systems`, tests the adapters on Windows and macOS.

## Repository tools

They are in `scripts/`, need stable Rust 1.80 and Git, and are not part of any release:

```bash
cargo run --quiet --manifest-path scripts/Cargo.toml -- COMMAND
```

| Command | Purpose |
|---|---|
| `preflight` | Check the structure: required files, versions, changelogs, JSON, schemas, submodules and project boundaries |
| `package PROJECT` or `package all` | Build release ZIPs in `_release_assets/built/` from the files that Git tracks. It stops if a dataset is still a Git LFS pointer |
| `package PROJECT --historical VERSION` | Print the path of a preserved ZIP. It builds nothing |
| `check-isolation [ZIP ...]` | Reject integration code, Git metadata and local assistant or cloud state in release ZIPs |
| `check-hermes-atlas --hermes PATH --atlas PATH` | Run both executables together: a successful run, a failed one and a malformed manifest |

`scripts/publish_github_releases.sh` publishes releases. [RELEASES.md](RELEASES.md) explains it. Test the tools with `cargo test --manifest-path scripts/Cargo.toml`.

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

## What the checks do not cover

| Gap | Detail |
|---|---|
| Packaging | The ZIP check rejects some paths and requires one top folder. It does not run the packaged project |
| ATLAS app | The `macos` job draws it and opens it. Its pictures were reviewed on 2027-01-01. Nobody has used the app by hand |
| GAIA dashboard | `tests/browser.R` passed on Linux on 2027-01-01 in Chrome, Edge, Firefox and WebKitGTK, from 320 to 1920 pixels wide. On GitHub it also passed in Safari and in an iPhone simulator. The pictures of Safari on macOS are blank, so nobody has seen the dashboard there, and no real phone has been used |
| Platforms | The Windows and macOS jobs passed on 2027-01-01, except the one of SPARTAN on macOS, which GitHub cancelled in the queue. Windows and macOS only run one version of each language |
