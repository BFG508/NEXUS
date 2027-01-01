# LEVI 🛰️

**L**ambert & **E**phemeris-based **V**elocity **I**ntegrator

LEVI is a MATLAB orbital-mechanics suite for exploring Lambert boundary-value solutions, transfer timing, two-body propagation, and selected zonal-perturbation studies. Multiple solver implementations are kept together so transfer solutions can be compared within one engineering sandbox.

The project is intended for algorithm study, numerical comparison, and NEXUS trajectory experiments. It is not a mission-design/flight-dynamics qualification library, and current cross-project scripts use simplified assumptions where a full mission or navigation model would require additional geometry, uncertainty, ephemerides, and operational constraints.

## Core capabilities

### Lambert solver suite

`func/` contains multiple Lambert solution paths:

- `lambertUniVar.m` — universal-variable formulation;
- `lambertGauss.m` — Gauss formulation;
- `lambertb.m` with `kbatt.m` / `seebatt.m` — Battin implementation and helpers;
- `lambhodograph.m` — hodograph-based solution;
- `lambertmin.m` — minimum-energy transfer reference.

The suite is designed for comparative study; agreement between algorithms should be checked for the specific geometry/time-of-flight regime being analyzed.

| Solver | Direction | Revolutions | Orbits |
| --- | --- | --- | --- |
| `lambertUniVar` | both | any, two branches each | elliptic and hyperbolic |
| `lambertb` | both | any, two branches each | elliptic and hyperbolic |
| `lambertGauss` | both | 0 | elliptic |

`lambertUniVar` is the reference solver. Battin iterates without a bracket, so it can stop without an answer.

Every solver propagates its solution with `kepler` and returns `ok` only if it reaches the target with a relative error below 1e-6. Otherwise the status gives the reason and the velocities are `NaN`. A transfer of 180 degrees is always an error, because two aligned positions do not define a plane.

Distances are in km, times in s, angles in rad and `mu` in km^3/s^2. All vectors use one inertial frame centred on the body.

### Transfer timing and ΔV optimization

`optimizationSimplex.m` and `costDeltaV.m` provide a custom simplex-based search over transfer timing/cost. `computeTBI.m` gives rough multi-revolution times that do not depend on the geometry.

### Two-body propagation

`kepler.m` propagates elliptic, parabolic and hyperbolic orbits forwards and backwards. Tests compare it with `ode113`: positions agree within 1 m after several revolutions. `run_demo.m` supplies a minimal command-line-compatible demonstration independent of the Live Script.

### Zonal perturbation exploration

`zonalEquationMotion.m` supports numerical propagation with Earth zonal-harmonic terms used by the project to explore J2/J3 effects against a two-body reference. The axis of the body is `z`. Tests compare both terms with the numerical gradient of their potentials.

### Live engineering demonstration

`LEVI.mlx` is the richer interactive demonstration containing multi-solver comparisons, optimization cases, and plotting. It is retained as a presentation/analysis layer rather than the only executable entry point.

## NEXUS integration

LEVI owns orbital-mechanics calculations and remains independently executable. Repository-level adapters under `../integration/` build `nexus.trajectory_request.v1` from upstream stellar and communication state. The standalone LEVI release deliberately contains no NEXUS-specific integration scripts.

This replaces the earlier pattern of embedding SCALE-like, BEAM-like, or sibling-specific proxy logic inside MATLAB scripts.

## Reproducibility

Use the scriptable `run_demo.m` and MATLAB tests for clean-start regression rather than relying only on the execution state embedded in `LEVI.mlx`.

Cross-project analyses should preserve the producer input file, MATLAB release, numerical parameters, and Git commit/tag used. Stochastic compatibility scripts should record their configured seed when applicable.

## MATLAB requirements

The core project is MATLAB code and uses standard numerical functions including ODE integration. No external toolbox is intentionally required for the basic two-body/Lambert core documented here.

A reasonably recent MATLAB release is recommended. GitHub Actions provides the clean-environment MATLAB check for the repository project line.

## Repository structure

```text
LEVI/
├── func/
│   ├── arrivesAtTarget.m          Check shared by the Lambert solvers
│   ├── computeTBI.m               Multi-revolution timing helper
│   ├── costDeltaV.m               Optimization cost
│   ├── findc2c3.m                 Stumpff functions
│   ├── kepler.m                   Two-body propagation
│   ├── lambertGauss.m             Gauss Lambert solver
│   ├── lambertUniVar.m            Universal-variable Lambert solver
│   ├── lambertb.m                 Battin Lambert solver
│   ├── lambertmin.m               Minimum-energy transfer
│   ├── lambhodograph.m            Hodograph solver
│   ├── optimizationSimplex.m      Timing/ΔV optimization
│   └── zonalEquationMotion.m      Zonal-perturbation ODE
├── tests/
│   ├── test_smoke.m               MATLAB smoke tests
│   └── test_solvers.m             Checks against independent references
├── LEVI.mlx                       Interactive Live Script
├── run_demo.m                     Scriptable demonstration
├── CHANGELOG.md
├── VERSION
└── README.md
```

## Usage

From MATLAB, execute the reproducible demonstration:

```matlab
run('LEVI/run_demo.m')
```

For interactive analysis, open:

```text
LEVI.mlx
```

## Tests and CI

Run the MATLAB tests from the repository root with:

```matlab
addpath('LEVI/func');
results = runtests('LEVI/tests');
assertSuccess(results);
```

`.github/workflows/levi.yml` uses MATLAB Actions to execute the test suite on a clean runner.

## Important modeling assumptions

- The Lambert implementations solve idealized boundary-value problems and must be checked for the intended geometry/time-of-flight branch.
- `run_demo.m` uses a two-body Earth reference and is a smoke demonstration, not an orbit-determination scenario.
- J2/J3 studies are limited to the force model implemented in `zonalEquationMotion.m`.
- NEXUS adapters are repository-level consumers/producers; the standalone LEVI release contains no sibling-model proxy implementations.
- LEVI is an engineering study suite, not flight-certified GNC/FDS software.
