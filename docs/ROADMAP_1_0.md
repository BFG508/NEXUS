# NEXUS: roadmap to stable projects and integrations

Proposed plan, based on the audits of 2026-10-23 and 2027-01-01 at `4001725`. No versions or
interfaces are changed by this document. All releases remain independent.
ETHOS is already 1.1.0; the other ten projects need stabilization work before
their first 1.0.0. A successful fixture or a version-number edit is insufficient.

The baseline CI inventory, gaps and future commit procedure are in
`CI_CHECKS.md`. Milestones below are ordered by dependencies and acceptance
criteria rather than speculative calendar dates.

## Audit of 2027-01-01

This audit read the sources at `4001725`, ran the native suites in a clean copy
and reproduced each defect below, except where the text says "by reading". All
the suites pass. The defects sit in code that no test reaches, so green CI does
not show that a project is ready for 1.0.

### Defects found

All of them are fixed: D1 to D20 in the patch release of their project (0.1.1, and
0.3.1 for EDEN), and D20 to D23 in the repository tools. Each fix has a test that
fails with the old code. The table describes the code before the fixes.

"Silent" means that the program returns a wrong result with a success status.

| ID | Project | Defect | Evidence | Silent |
|---|---|---|---|---|
| D1 | LEVI | `zonalEquationMotion.m` computes the J3 acceleration with the wrong power of `r`, and a wrong sign and factor in `z`. | At a radius of 7,366 km it returns about 1e-12 km/s². The gradient of the J3 potential gives 2e-8. J2 matches its gradient. | Yes |
| D2 | LEVI | `lambertGauss` and `lambertb` fail on long-way transfers (`dm = 'L'`). | They return `ok` and miss the target by 9,200 to 14,300 km after integration with `ode113`. `lambertUniVar` arrives within 1e-6 km. | Yes |
| D3 | LEVI | The high-energy multi-revolution branches do not work. | `lambertb` calls `lambhodograph` with seven arguments, and it takes six. `lambertUniVar` gets an empty search interval from `computeTBI` and does not converge. | No |
| D4 | LEVI | `kepler` fails on some eccentric arcs of more than one revolution that start away from periapsis. | Errors of 11,000 km or more at 2.3 periods of the reference orbit. It reports the failure in `errFlag`. | No |
| D5 | SPARTAN | `WS-MULTIPLIER PIC 9(03)` overflows in `SPARTAN-PHYSICS`. | Refuel 20 adds 0 to delta-v instead of 1000. Damage 50 subtracts 250 instead of 1250. Refuel fails from 20 and damage from 40. | Yes |
| D6 | SPARTAN | The import tool accepts integrity 999 and non-numeric fields, then empties the queue. It exits with 0 when the database is missing. | The snapshot then contains `xyzabcde`, and the contract adapter crashes on it. | Yes |
| D7 | AEGIS | `Ctmc::steady_state` stops when the step is small, not when the residual is. | A stiff chain of three states returns [1/3, 1/3, 1/3]. The exact result is [0.6, 0.2, 0.2]. | Yes |
| D8 | AEGIS | `Ctmc::transient` starts from `exp(-qt)`, which underflows. | It fails with `qt` above about 745, for any number of terms. | No |
| D9 | AEGIS | OR gates lose rare events to cancellation. | 1e-17 OR 2e-17 returns 0. | Yes |
| D10 | SCALE | `expectedMean` ignores keep and exploding modifiers, and it drives the PI controller. | `4d6kh3` reports 14.0 and the real mean is 12.24. `1d6!` reports 3.5 and the real mean is 4.2. | Yes |
| D11 | SCALE | The fusion filter makes the extremes unreachable, so the Markov thresholds in `data/` do not work. | In 200,000 rolls, `1d20` never gives 1 or 20, and `1d100` never passes 95. `Solar_Flare` needs 98, and it is not a defined state either. | Yes |
| D12 | HERMES | The CLI does not handle signals. | After SIGTERM the manifest stays in `running` forever. | Yes |
| D13 | HERMES | A timeout only kills the direct child. | A grandchild of `sh` keeps running after the timeout. | Yes |
| D14 | HERMES | One failure blocks every later step, also the independent ones. JSON scenarios accept unknown keys. | `b_indep` is blocked by `a_fail`. `dependson` passes validation and the dependency is lost. A step may also be named `..`, which moves its artifact directory. | Partly |
| D15 | ATLAS | `artifacts --verify` prefers the recorded absolute path to the run that it was given. | A copy with a modified artifact is `verified`, because ATLAS hashes the original. | Yes |
| D16 | ATLAS | The validator does not compare the run with its steps, and `discover` skips corrupt runs without a message (by reading). | A `succeeded` run with a `failed` step is valid. | Yes |
| D17 | GAIA | The ESI omits the `1/n` of the published exponents. | With the published form, Mars gives 0.70. With the GAIA form it gives 0.24 for the same inputs. The README says "ESI-inspired", so choose a form and document it. | Yes |
| D18 | GAIA | Biosphere classes compare an equilibrium temperature with surface limits. | Earth scores ESI 1.00 and is classified as `Tardigrade (Cryptobiosis)`. | Yes |
| D19 | ASTRA | Every generator uses the global RNG, and `system_summary` draws random civilizations (by reading). | Printing a system changes the next one, and two prints of one system differ. | Yes |
| D20 | Integration | `eden_initialization_to_config.py` drops `genome_centers`, and EDEN cannot receive them (by reading). | Part of each ETHOS mapping never reaches EDEN. | Yes |
| D21 | Integration | SPARTAN snapshots carry no pointing data, so BEAM assumes a perfect aim. | Every link from a real snapshot is `NOMINAL` with gain 1. AEGIS and LEVI then receive a constant. | Yes |
| D22 | Integration | Contracts only check the top-level keys. | `"assets": "text"` is valid. | Yes |
| D23 | Releases | The packager walks the disk instead of Git, and its exclusion list lacks `.hermes`. | A local run under `HERMES/scenarios/.hermes` enters the ZIP, and `check_release_isolation.py` approves it. | Yes |

### Distance to 1.0

ETHOS is already stable. The others are ordered from the least to the most
work. Each one also needs the common criteria below.

| Project | Solid today | Left for 1.0 |
|---|---|---|
| ETHOS 1.1.0 | Broad suite, pipeline, strict errors. | Nothing for 1.0. Export the real corpus language and version instead of the fixed `en` in the adapter. |
| BEAM 0.1.0 | Correct array factor and input checks. | Analytic nulls, endfire and grating-lobe references. A limit for the broadside beamwidth formula. A CLI or a declared library API. |
| HERMES 0.1.0 | Parser, DAG, manifests, clean `vet` and race detector. | D12 to D14. Tests for the CLI, manifest, artifact and telemetry packages, which have none of their own. A written Scenario v1 and manifest v1. |
| ATLAS 0.1.0 | Core and CLI on Linux. | D15 and D16. CLI tests. The decision about the SwiftUI app. |
| AEGIS 0.1.0 | Closed forms, Monte Carlo and Wilson intervals. | D7 to D9. Strict keys in TOML and JSON, because unknown and duplicate TOML keys pass today. Fault trees and Markov chains only exist in the library, so add them to the CLI or declare them library-only. |
| EDEN 0.3.0 | Broad suite and uncertainty tools. | D20. Reject unknown keys in the configured runner and expose the evolution modes. Move GLMakie out of the hard dependencies. |
| ASTRA 0.1.0 | Scaling relations and unit handling. | D19. One testset with eight checks is not enough: add HZ, temperature, mass and radius references. Align the documented habitable range, 260 to 350 K, with the code, 250 to 360 K. |
| GAIA 0.1.0 | Reproducible ETL and server tests. | D17 and D18. State on the dashboard that biosignatures are simulated from the ESI, so they are not independent evidence. Empty and malformed catalogs. |
| SPARTAN 0.1.0 | Import and snapshot work with valid data. | D5 and D6. A non-interactive interface for the physics, because it can only be reached from the terminal screens. Recovery and duplicate tests. |
| SCALE 0.1.0 | Parser and JSON loading. | D10 and D11. Injectable seed and state instead of global objects. Limits for the quantity of dice. A native event exporter, which does not exist. |
| LEVI 0.1.0 | `lambertUniVar` with zero revolutions or low energy, `kepler` on usual arcs, J2. | D1 to D4. Four smoke tests cover two of the solvers. Validate or withdraw each solver. Read requests and export results, which does not exist. |

### Reproducibility gaps

- `Manifest.toml` is ignored, so ASTRA and EDEN resolve new dependencies on each
  run. Commit the manifests of the supported Julia version.
- SCALE has no `project/build.properties`, so the sbt version floats.
- AEGIS uses the `stable` toolchain without a `rust-version`.
- No workflow sets `timeout-minutes` or `permissions`.
- ATLAS, HERMES and AEGIS 0.1.0 were published on 2026-10-23, but `RELEASES.md`
  still calls them planned.

### Native runs

| Suite | Runtime | Result |
|---|---|---|
| AEGIS | Rust 1.101 | 21 tests passed, Clippy clean |
| ASTRA | Julia 1.10.10 | 8 checks passed |
| ATLAS | Swift 6.3, CI uses 6.0.3 | 17 tests passed |
| BEAM | Python 3.13 | 16 tests passed |
| EDEN | Julia 1.10.10 | 70 checks passed |
| ETHOS | Julia 1.10.10 | Suite and test pipeline passed |
| GAIA | R 4.3.3, restored `renv.lock` | ETL and 16 checks passed |
| HERMES | Go 1.22.12 | Tests passed with the race detector, `go vet` clean |
| LEVI | MATLAB R2024a | 4 tests passed |
| SCALE | JDK 21, CI uses 17 | 6 tests passed |
| SPARTAN | GnuCOBOL 3.1.2, Python 3.13 | 2 tests passed |
| Integration | Python 3.13 | 9 tests passed |

The HERMES smoke scenario and the joint check of HERMES and ATLAS also passed.
The ATLAS app and the GAIA dashboard in a browser did not run in this audit.

### Decisions for the owner

1. **SCALE dice.** Keep fair dice by default and offer the fusion filter as an
   optional mode (recommended), or keep the filter and rescale the thresholds.
2. **ATLAS scope.** Core and CLI on Linux, with the SwiftUI app marked as
   experimental (recommended), or a new interface that can be tested on Linux.
3. **GAIA index.** Use the published exponents (recommended, every score
   changes), or keep the current formula under another name.
4. **LEVI solvers.** Support `lambertUniVar` in 1.0 and mark the others as
   experimental until they pass the same references (recommended), or fix all.

### Order of work

1. **Repository.** D23, the reproducibility gaps and the CI gaps of Milestone 0.
2. **Silent defects.** D1, D2, D5 to D7, D9 to D13 and D15 to D19. Write the failing
   test first and release each project as 0.1.1. No contract changes here.
3. **Contracts.** D20 to D22 and Milestone 1. This comes before the new
   interfaces, because they depend on it.
4. **First 1.0 group.** HERMES, BEAM, ATLAS and AEGIS, in that order. HERMES
   goes before ATLAS, which reads its manifests.
5. **Second group, with its integrations.** ASTRA and GAIA with I1, EDEN with
   I2, SCALE and SPARTAN with I3 and I4, LEVI with I6.
6. **Campaign and releases.** Milestones 4 and 5.

## Stable release acceptance criteria

Every project needs a documented public API/CLI and input/output contract,
supported runtime/platforms, explicit model assumptions, error behavior and
compatibility policy. Native tests must cover ordinary, boundary and failure
cases, plus model-specific numerical references where appropriate.

Every participating integration needs real producer-to-consumer execution,
units and reference frames, stable IDs, version compatibility, provenance and
explicit mapping policies. Test deterministic replay, missing/invalid input,
schema-version mismatch and upstream failure propagation. Numerical tolerance
and stochastic uncertainty must be specified before evaluating results.

Release acceptance also requires clean-start execution from the isolated ZIP,
dependency/data setup without local caches, consistent version/changelog/CLI
metadata, archive/source isolation and green relevant CI. Preserve every
published historical tag and asset. Future release dates must follow the
approved chronology; do not invent dates for unfinished milestones.

## Milestone 0: predictable checks before commits

Do this before the next implementation batch:

1. Adopt `CI_CHECKS.md` and the repository agent/contributor instructions. Map
   each proposed change to the actual jobs, runtime dependencies and data inputs.
2. Finish diagnosing LEVI's current MATLAB-setup run. Add appropriate setup/job
   timeouts and separate setup failures from numerical-test failures.
3. Reconcile CI documentation and trigger coverage; declare Rust explicitly for
   HERMES smoke. Check action inputs and versions before modifying workflows.
4. Add a small, tested local check dispatcher under `scripts/` that selects
   affected checks from a base revision, prints commands/environments and exits
   nonzero when required checks fail or cannot run. Include new/staged files,
   shared workflows, producer/consumer dependencies and packaging changes.
5. Validate the dispatcher against changed-path fixtures, including negative
   cases where an affected consumer would otherwise be skipped. Keep the YAML
   authoritative; check synchronization instead of maintaining divergent recipes.

Exit: each relevant job has an executable local recipe and setup requirements;
results identify the checked revision/diff, skips and limits. GitHub is the
independent verification after a push, not the first place code is exercised.

## Milestone 1: stable contracts and provenance

Build an explicit compatibility matrix for project versions, adapters, schema
versions and runtime versions. Give the integration layer its own compatibility
release identifier, separate from individual project versions; do not merge
integration code into standalone project ZIPs.

Specify required nested fields, units, finite numeric values, ranges, optional
values, unique IDs and referential integrity for all nine current scientific
contracts. Complete and validate the JSON Schemas, then add semantic checks
that schemas cannot express. Keep fixture tests and add malformed nested data,
unknown versions, missing policy, duplicate IDs and inconsistent-units cases.

Define HERMES Scenario/Run Manifest/telemetry and AEGIS report compatibility
alongside these scientific contracts. Add a trajectory-result contract for LEVI
and any explicit scenario-policy contracts needed for society/events. Adding
new mandatory fields to a published v1 contract is a compatibility decision:
introduce a new version and tested migration where needed; do not silently
invalidate old v1 artifacts.

Read producer versions from authoritative metadata instead of adapter constants.
Preserve source `system_id`, entity IDs, language, seed, policy identifier,
configuration and input/output hashes. In particular, audit GAIA's currently
generic exported `system_id` and ETHOS export's fixed `analysis_language`.

Exit: valid old artifacts have a defined supported path; invalid nested contracts
are rejected before invoking consumers; complete compatibility/provenance
fixtures run in CI with documented expected diagnostics.

## Milestone 2: stabilize each project

Intermediate versions are proposed checkpoints, not mandatory SemVer steps.
An RC is published only when the corresponding 1.0 acceptance criteria hold.

| Project / current version | Proposed route and required stabilization | Evidence required for 1.0 |
|---|---|---|
| **ASTRA / 0.1.0** | 0.2: explicit RNG ownership, units and generator invariants. 0.3: stable stellar/planet/system API and exporter, supported proxy definitions and domains. | Analytic/reference cases, invalid inputs, deterministic replay under pinned runtime, unit-conversion tests, generated-sector checks, actual ASTRA-to-GAIA execution. Expand the current short smoke suite. |
| **GAIA / 0.1.0** | 0.2: reproducible ETL/dictionary inputs and LFS/fresh setup. 0.3: stable ESI/biology/chemistry APIs, missing-data policy, lineage and dashboard behavior. | Earth/reference values, monotonicity/domain checks, malformed and empty catalogs, NA propagation, thermal boundaries, biosignature dictionary checks, headless Shiny server tests and real ASTRA input through R output. |
| **ETHOS / 1.1.0** | Maintain the existing stable API at a compatible 1.x version; do not downgrade or reissue 1.0.0. Stabilize the exported profile and policy bridge. | Preserve document boundaries, language guards, rank-safe alignment and bootstrap support. Run real synthetic-corpus pipeline, validate exported language/metadata/uncertainty and consume its policy-derived configuration in EDEN. |
| **EDEN / 0.3.0** | 0.4: stable configuration/metrics and explicit initial-state semantics. 0.5: reproducible experimental/theory validation and society export. | Energy/population invariants, memory bounds, seeded ensembles and UQ behavior, invasion/ESS edge cases, documented ABM-to-replicator comparisons, real ETHOS-policy input and society output consumed downstream. |
| **SCALE / 0.1.0** | 0.2: injected/resettable randomness and state, stable dice/error semantics. 0.3: tested Markov engine and native stochastic-event exporter/CLI. | Parser properties and invalid/large expressions, seeded replay, controller/state reset, transition validation and declared distribution behavior. Real Scala events enter COBOL persistence. Do not require uniformity of a deliberately transformed distribution. |
| **SPARTAN / 0.1.0** | 0.2: stable record/import/snapshot contract and input validation. 0.3: persistence/recovery and supported tactical-state operations. | Compile/run all four programs, import/update/idempotence/duplicate/overflow/bad-record cases, restart/recovery behavior, cross-check snapshots against real database contents and downstream BEAM inputs. |
| **BEAM / 0.1.0** | 0.2: stable ideal-array API, units and supported domain. 0.3: stable steering/communication output and explicit scenario assumptions. | Broadside/endfire and analytic references, phase/sign/normalization checks, symmetry and nulls, pointing-error extremes, invalid/nonfinite inputs, real SPARTAN snapshots and explicit reliability/trajectory consumers. RF link budgets/coupling remain outside 1.0 unless separately specified and validated. |
| **LEVI / 0.1.0** | 0.2: characterize each solver's valid geometry/branch and failure modes. 0.3: stable request/result interface, units/frames/epochs and tolerances. | Circular/eccentric references, multi-revolution and near-degenerate cases for supported solvers, independent propagation residuals, conservation checks and deterministic diagnostics. Execute actual MATLAB on real generated requests; a Python surrogate or generated request alone is insufficient. |
| **AEGIS / 0.1.0** | 0.2: stable configuration/report contracts and systematic numerical domains. 0.3: validated uncertainty and performance limits for the supported model scope. | Closed-form reliability/availability references, fault-tree independence checks, CTMC normalization/convergence including difficult rate/time scales, Monte Carlo sampling checks with predeclared tolerances, policy sensitivity and real integration inputs. |
| **HERMES / 0.1.0** | 0.2: stable attempt/process/failure lifecycle, cancellation and provenance. 0.3: compatibility/replay plus concurrency/retry/resume only if included in the agreed stable scope. | DAG/parser/error tests, missing executables/artifacts, environment/path behavior, process-tree timeout/cancellation, partial-run recovery semantics and interruption-safe manifests. Real native multi-runtime scenarios; race detection and vet where supported. |
| **ATLAS / 0.1.0** | 0.2: strict lifecycle/run consistency, relocation and malformed-input handling. 0.3: stable offline consumption, comparison/discovery and presentation model. | Linux compilation/tests of Core/CLI; successful, failed, blocked, interrupted and incompatible HERMES records; corrupted/missing artifacts; telemetry and large-run limits. Test presentation logic outside SwiftUI. See explicit GUI scope below. |

These requirements define a stable documented research/engineering scope, not
flight qualification or scientific validation of arbitrary cross-domain models.

### Scope decisions before starting 0.2 work

The existing AEGIS, HERMES and ATLAS READMEs list substantial future features:
correlated failures/rare-event methods; distributed executors/live APIs; live/3D
visualization. Record which are required for the first stable product and which
remain future versions. Do not assume implementing every roadmap idea is needed
for a useful 1.0, or silently claim an unimplemented feature as stable.

With the user's current no-macOS constraint, the proposed ATLAS 1.0 support
boundary is the Linux-tested Core/CLI and portable presentation logic. SwiftUI
sources remain explicitly experimental and outside the stable support promise.
Syntax parsing is not a simulated GUI test. If a stable graphical application
is required for ATLAS 1.0, add a genuinely Linux-testable frontend and its UI
tests before releasing; a whole-app stability claim cannot rest on parsing.

## Milestone 3: real integrations, in dependency order

Use small, deterministic native runs for routine checks and broader scientific
campaigns separately. Keep fixture tests as fast checks; label them distinctly
from runtime end-to-end evidence. A missing runtime must not silently skip a
required release gate.

| Work package | Existing boundary | Required real execution and acceptance |
|---|---|---|
| **I1: ASTRA to GAIA** | Julia stellar exporter; Python CSV translator; R exporter. | Generate an actual stellar system, convert it, run GAIA ETL/models and export validated habitability. Preserve units, IDs, seed and missing-value semantics; cover empty/invalid catalogs. |
| **I2: ETHOS to EDEN** | Profile exporter; explicit mapping policy; EDEN TOML converter. | Run a real synthetic-corpus ETHOS pipeline, export actual results, validate language/UQ, apply a recorded policy, run EDEN and validate its society output. No semantic-shift-to-morality equivalence is inferred. |
| **I3: scenario to SCALE** | EDEN society exporter exists; no society-to-SCALE adapter is present. | Define and implement an explicit society-to-event scenario policy, consume society output in Scala and emit versioned native SCALE events. If stellar/habitability data sets EDEN initial conditions, specify and test that separate policy too. |
| **I4: SCALE to SPARTAN to BEAM** | Event fixture and Python tactical transformer; real BEAM functions. | Produce an event in Scala, translate to the documented COBOL import, update an actual indexed database, export the native snapshot, then evaluate BEAM. Compare state transitions and errors; retain the Python transformer only as an explicitly labelled adapter/reference. |
| **I5: tactical/communication state to AEGIS** | Explicit reliability-policy builder and real AEGIS analysis. | Use native I4 outputs, validate policy units/domains and record its hash. Compare suitable analytic references; reject missing or unsupported policies. Do not interpret tactical integrity as an observed failure rate. |
| **I6: ASTRA/BEAM to LEVI** | Request builder exists; no runtime consumer/result export is in the central smoke. | Specify epoch, state vectors or complete orbital elements, central-body parameters, units/frames and time of flight. Define how communication constrains the scenario. Invoke actual MATLAB solvers and export a trajectory result checked through propagation residuals. Semimajor axis/eccentricity alone do not determine a unique transfer. |
| **I7: HERMES to ATLAS** | Real Linux CLI interoperability already runs in CI. | Extend it to native I1-I6 scenarios, failures, cancellation, partial outputs, relocation, bad hashes and supported contract versions. Display provenance without treating successful execution as scientific evidence. |

Exit: all seven boundaries have producer/consumer tests with actual runtimes,
negative cases, compatibility records and inspectable artifacts. The complete
system is a dependency graph of explicit scenarios, not a claim of one unified
physical/social theory.

## Milestone 4: release candidates and complete campaigns

1. Pin supported runtime/dependency/input combinations and reproducibility
   expectations. Fixed seeds alone do not guarantee bitwise replay across
   arbitrary runtimes or numerical libraries.
2. Execute real small scenarios covering the scientific branches I1-I6 under
   HERMES; inspect each resulting run with ATLAS. Include deliberate upstream
   failures and verify blocked consumers, terminal manifests and diagnostics.
3. Run declared numerical/statistical validation campaigns over representative
   seeds and parameter domains. Store reports as CI artifacts with hashes,
   commands and tolerances, keeping large generated results out of Git.
4. Build every candidate ZIP, unpack into an isolated temporary directory and
   execute native installation/tests/examples without sibling source access.
   Verify MIT license, version agreement, expected contents, no local metadata,
   no unresolved LFS pointers and no hidden dependency on repository adapters.
5. Freeze the integration compatibility matrix and publish RCs independently.
   Any correctness/compatibility regression blocks only the affected release
   and dependent integration paths, while unaffected work can continue.

Exit: each target candidate satisfies the stable criteria and every required
edge passes with the declared candidate versions. No unexecuted/placeholder
test is counted as evidence.

## Milestone 5: stable releases

Promote eligible projects independently. Keep ETHOS at its compatible stable
1.x line. Publish HERMES before the ATLAS release that consumes its finalized
contract; publish producer/consumer groups only when their matrix entries pass.
No dependency cycle requires changing all VERSION files on the same day.

For each release, commit metadata/docs, execute the pre-commit checks, push only
when authorized, wait for relevant GitHub checks, then use the append-only
publisher with explicit approved dates. Recheck uploaded ZIP hashes, isolated
automatic source trees and preservation of the established history.

Completion means all 11 projects are at least 1.0.0, all seven integration
boundaries pass with those exact supported versions, the integration
compatibility baseline is recorded, and every unsupported feature/platform is
labelled honestly. Updating the version table without that evidence does not
complete this plan.

## First implementation batch

Start with steps 1 and 2 of the order of work in the audit above. Then continue
with the contracts and the two groups of projects. Advance the stable API and
the numerical suite of each project together with the integration that uses it.
No new release is needed just to publish this plan.
