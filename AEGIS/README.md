<p><img src="brand/logo.svg" alt="AEGIS logo" width="96"></p>

# AEGIS

**Autonomous Engine for Graded Integrity & Survivability**

AEGIS is a dependency-free Rust engine for reliability, availability and mission-survivability studies. It provides deterministic analytical models, continuous-time Markov analysis, independent-event fault trees, reproducible Monte Carlo simulation, and portable TOML/JSON configuration without embedding any NEXUS-specific assumptions.

AEGIS is an engineering analysis tool, not a certification authority. Its numerical outputs require independent verification and validation before they can support qualification, mission assurance, or safety decisions.

## Core capabilities

AEGIS implements:

- exponential lifetime models;
- Weibull lifetime models;
- component MTTF;
- repairable steady-state availability for exponential components;
- series, parallel, and k-out-of-n architectures;
- heterogeneous k-out-of-n reliability through Poisson-binomial dynamic programming;
- independent-event AND/OR fault trees;
- finite-state continuous-time Markov chains (CTMCs);
- transient CTMC probabilities by uniformization;
- CTMC steady state by direct elimination;
- reproducible Monte Carlo mission survival;
- Wilson 95% confidence intervals for Monte Carlo survival probability;
- TOML and JSON configuration inputs;
- machine-readable JSON analysis outputs;
- a dependency-free CLI;
- unit, integration, edge-case, and numerical regression tests;
- a standard-library Monte Carlo benchmark.

## Scope and boundaries

The standalone project is domain-agnostic. It understands components, lifetime distributions, repair rates, system architectures, state-transition generators, and probabilities. It does **not** know what a spacecraft, tactical asset, antenna, trajectory, or NEXUS project is.

Cross-project mappings must therefore remain outside AEGIS:

```text
NEXUS project output
        |
        v
explicit integration policy + adapter
        |
        v
AEGIS configuration
        |
        v
AEGIS analysis
```

This prevents domain-specific assumptions from being hidden inside the reliability engine.

## Mathematical model

### Exponential lifetime

For constant failure rate \(\lambda\),

\[
R(t)=e^{-\lambda t},
\qquad
\mathrm{MTTF}=\frac{1}{\lambda}.
\]

For a two-state repairable component with repair rate \(\mu\),

\[
A_\infty=\frac{\mu}{\lambda+\mu}.
\]

### Weibull lifetime

For shape \(k>0\) and scale \(\eta>0\),

\[
R(t)=\exp\left[-\left(\frac{t}{\eta}\right)^k\right],
\]

and

\[
\mathrm{MTTF}=\eta\,\Gamma\left(1+\frac{1}{k}\right).
\]

### System architectures

For independent series components,

\[
R_\mathrm{series}=\prod_i R_i.
\]

For independent parallel components,

\[
R_\mathrm{parallel}=1-\prod_i(1-R_i).
\]

For a heterogeneous k-out-of-n architecture, AEGIS evaluates the probability of at least \(k\) surviving components with dynamic programming rather than assuming identical component reliabilities.

### Continuous-time Markov chains

A CTMC is represented by generator matrix \(Q\), with non-negative off-diagonal transition rates and rows summing to zero. Transient probabilities are computed by uniformization using

\[
P=I+\frac{Q}{q},
\]

where \(q\) is chosen above the maximum exit rate. Long intervals are split into steps, and each step stops when the remaining Poisson tail is below the tolerance. The steady state comes from GTH elimination on the closed class. A chain with several closed classes has no unique steady state and is an error.

### Monte Carlo

Each component lifetime is sampled directly from its configured distribution. System survival is evaluated with the same architecture semantics used by the analytical model. AEGIS uses a local SplitMix64 generator so identical seeds produce identical simulations across runs without global RNG state.

## Repository structure

```text
AEGIS/
├── README.md, CHANGELOG.md, VERSION
├── Cargo.toml, Cargo.lock
├── brand/logo.svg
├── src/
│   ├── main.rs                 Command line
│   ├── lib.rs                  Public API
│   ├── error.rs                Public error type
│   ├── models/                 Components, systems, architectures
│   ├── reliability/            Exponential, Weibull and system models
│   ├── io/                     TOML and JSON configuration, JSON reports
│   ├── fault_tree.rs           Independent-event AND/OR trees
│   ├── markov.rs               CTMC validation and solvers
│   ├── metrics.rs              MTTF and availability helpers
│   └── monte_carlo.rs          Reproducible mission simulation
├── examples/                   Configurations, and studies of fault trees and Markov chains
├── tests/                      Black-box and numerical tests
└── benches/                    Performance benchmark
```

## Build and test

AEGIS requires Rust 1.80 or later.

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Run the benchmark:

```bash
cargo bench --bench monte_carlo
```

## CLI

Show the version:

```bash
cargo run -- version
```

Validate a configuration:

```bash
cargo run -- validate examples/example.toml
cargo run -- validate examples/example.json
```

Run an analytical study:

```bash
cargo run -- analyze examples/example.toml
cargo run -- analyze examples/example.toml --output results.json
```

Run Monte Carlo using configuration defaults:

```bash
cargo run -- monte-carlo examples/example.toml
```

Override the number of runs and seed:

```bash
cargo run -- monte-carlo examples/example.toml --runs 100000 --seed 1234 --output mc.json
```

The CLI writes JSON to stdout unless `--output` is provided. `demo` runs a built-in study.

| Exit code | Meaning |
| --- | --- |
| 0 | The command succeeded |
| 1 | The configuration is invalid, the study failed or a file could not be read or written |
| 2 | The command line is wrong |

## Configuration

A minimal TOML configuration is:

```toml
name = "redundant_computer"
mission_hours = 1000.0
architecture = "parallel"
monte_carlo_runs = 50000
seed = 42

[[components]]
id = "computer_a"
distribution = "exponential"
failure_rate_per_hour = 1.0e-5
repair_rate_per_hour = 1.0e-2

[[components]]
id = "computer_b"
distribution = "weibull"
shape = 1.5
scale_hours = 80000.0
```

TOML (`.toml`) and JSON (`.json`) take the same keys. Unknown and repeated keys are errors. TOML is a subset: root keys, `[[components]]` tables, one value per line, strings, numbers and comments.

| Key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `name` | text | yes | Name of the system |
| `mission_hours` | number, 0 or more | yes | Mission time [h] |
| `architecture` | `series`, `parallel` or `k_out_of_n` | yes | How the components combine |
| `minimum_operational` | integer | only with `k_out_of_n` | Components that must work, from 1 to the number of components |
| `monte_carlo_runs` | integer, 1 or more | no, 10000 | Simulated missions |
| `seed` | integer, 0 to 2^64 - 1 | no, 42 | Seed of the simulation |
| `components` | list | yes, at least one | Parts of the system |

| Component key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `id` | text | yes | Unique name |
| `distribution` | `exponential` or `weibull` | yes | Lifetime model |
| `failure_rate_per_hour` | number above 0 | with `exponential` | Constant failure rate [1/h] |
| `shape` | number above 0 | with `weibull` | Shape parameter |
| `scale_hours` | number above 0 | with `weibull` | Scale parameter [h] |
| `repair_rate_per_hour` | number above 0 | no | Constant repair rate [1/h]. Only used for the steady-state availability of exponential components |

## Reports

### `aegis.analysis.v1`

`aegis analyze` writes this report. Probabilities go from 0 to 1.

| Field | Meaning |
| --- | --- |
| `schema`, `aegis_version` | Identify the report and its producer |
| `system_name`, `mission_hours`, `architecture` | Copied from the configuration. `architecture` is a label such as `2-out-of-n` |
| `system_reliability` | Probability that the system works for the whole mission, without repair |
| `system_steady_state_availability` | Long-term fraction of time that the system works, or `null` if a component has no repair model |
| `components[]` | `id`, `distribution`, `reliability`, `mttf_hours` [h] and `steady_state_availability` or `null` |

### `aegis.monte_carlo.v1`

`aegis monte-carlo` writes this report.

| Field | Meaning |
| --- | --- |
| `schema`, `aegis_version`, `system_name`, `mission_hours`, `architecture` | As above |
| `runs`, `seed` | Values used, after the command line options |
| `survived` | Missions in which the system worked until the end |
| `survival_probability` | `survived / runs` |
| `standard_error` | Binomial standard error. It is 0 when every run ends the same way, so use the interval |
| `ci95_lower`, `ci95_upper` | Wilson 95% interval |
| `analytic_reliability` | Exact value of the same model, for comparison |

## Reproducibility

AEGIS keeps simulation randomness local to each invocation. The report records the seed, requested run count, mission duration, and analytical baseline. Re-running the same configuration with the same seed produces the same Monte Carlo survival count.

## Numerical assumptions

- Component failures are statistically independent in the system-reliability and Monte Carlo models.
- Steady-state repairable availability is implemented only for exponential lifetime models.
- Weibull repair/rejuvenation processes are not inferred from an MTTF.
- Fault-tree basic events are treated as independent. Repeated event IDs, including across nested gates, are rejected because they require a dependent-event model.
- CTMC state spaces are finite and explicitly supplied by the caller.
- The uniformization solver is intended for moderate state spaces and engineering studies, not very large sparse generators.

## Stability

AEGIS 1.x keeps the configuration keys, both report schemas, the commands, the exit codes and the public Rust API stable. The text of `validate` and `demo` is for people and may change.

- A configuration that is valid in 1.0 stays valid, with the same meaning, in every 1.x release.
- A 1.x release may add optional configuration keys and report fields. It never removes, renames or changes the unit of one. Readers of a report must ignore fields that they do not know.
- The same configuration, run count and seed give the same number of survivors in every 1.x release, on every platform with the same mathematical library. A correction of a wrong result is the only exception, and the changelog says so.
- Any other change needs a new schema name and a new major release.
- The public items of the `aegis` crate follow the same rule.

CI tests Linux, Windows and macOS with stable Rust, and Linux with Rust 1.80, and the code uses only the standard library.

Fault trees and Markov chains are available from Rust, not from the command line, as `examples/` shows. Common-cause failures, maintenance policies, FMECA and importance sampling are not part of 1.0.

## Limitations

AEGIS is not a certified RAMS, FDIR, safety, or mission-assurance tool. It does not model every dependency between real failure modes, does not infer failure rates from operational telemetry, and does not replace domain-specific reliability data or independent engineering review.
