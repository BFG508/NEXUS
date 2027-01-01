# Audit before 1.0

Every project is at 1.0.0 or later. This document keeps the audit that led there, and what each 1.0.0 added. What the checks do not cover is in [CI_CHECKS.md](CI_CHECKS.md#what-the-checks-do-not-cover). Releases stay independent, and their dates are in [RELEASES.md](RELEASES.md).

The audit of 2027-01-01 read the sources at `4001725`, ran the native suites in a clean copy and reproduced each defect below, except where the text says "by reading". All the suites passed: the defects sat in code that no test reached.

## Defects found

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

## What each 1.0.0 added

Each one defines in its README what 1.x keeps stable, and has tests against references that do not come from its own code.

| Project | Added |
|---|---|
| BEAM | Exact half-power width, analytic nulls and grating lobes, strict case fields. |
| LEVI | Transfers from JSON files, orbital elements, published Lambert examples. |
| SPARTAN | Physics and database creation without a terminal, with exit codes. |
| GAIA | Catalog checks before the old table is replaced, and empty catalogs. |
| SCALE | A command for scripts with a seed and a JSON result. |
| ASTRA | Measured stars and Solar System temperatures as references. |
| EDEN | Every parameter in the configuration file. No graphics dependency. |
| HERMES | Written scenario and manifest formats, fixed exit codes, rejected YAML that it does not support. |
| AEGIS | Written case and report formats, fixed exit codes. |
| ATLAS | Tests of the command line. |

## Scope decisions

- SCALE rolls fair dice by default. The fusion filter is optional.
- ATLAS 1.0 covers the core and the command line on Linux. The SwiftUI app is experimental: CI only parses its sources.
- GAIA uses the published exponents of the Earth similarity index.
- LEVI keeps its solvers, and `lambertUniVar` is the reference. The hodograph solver and the simplex search are outside the stable interface.
- ASTRA and EDEN do not commit `Manifest.toml`, as Julia packages do. A seed repeats a result only with the same Julia and dependency versions, so save the manifest of a campaign with its results.

## Integrations

| Boundary | Runs with the real programs |
|---|---|
| ASTRA to GAIA | `native_models.yaml` |
| ETHOS to EDEN | `native_models.yaml`, with the synthetic corpus |
| SCALE to SPARTAN to BEAM | `native_events.yaml` |
| SPARTAN and BEAM to AEGIS | `native_events.yaml` |
| ASTRA and BEAM to LEVI | `native-transfer` job, from fixtures |
| HERMES to ATLAS | `nexus-tools check-hermes-atlas` |
