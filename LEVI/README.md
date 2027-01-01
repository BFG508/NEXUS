<p><img src="brand/logo.svg" alt="LEVI logo" width="96"></p>

# LEVI
**L**ambert & **E**phemeris-based **V**elocity **I**ntegrator

LEVI is a MATLAB orbital-mechanics suite for exploring Lambert boundary-value solutions, transfer timing, two-body propagation, and selected zonal-perturbation studies. Multiple solver implementations are kept together so transfer solutions can be compared within one engineering sandbox.

The project is intended for algorithm study, numerical comparison, and NEXUS trajectory experiments. It is not a mission-design/flight-dynamics qualification library, and current cross-project scripts use simplified assumptions where a full mission or navigation model would require additional geometry, uncertainty, ephemerides, and operational constraints.

## Core capabilities

### Lambert solver suite

`src/` contains multiple Lambert solution paths:

- `lambertUniVar.m`: universal-variable formulation;
- `lambertGauss.m`: Gauss formulation;
- `lambertBattin.m` with `battinK.m` / `battinXi.m`: Battin implementation and helpers;
- `lambertHodograph.m`: hodograph-based solution;
- `lambertMinEnergy.m`: minimum-energy transfer reference.

The suite is designed for comparative study; agreement between algorithms should be checked for the specific geometry/time-of-flight regime being analyzed.

| Solver | Direction | Revolutions | Orbits |
| --- | --- | --- | --- |
| `lambertUniVar` | both | any, two branches each | elliptic and hyperbolic |
| `lambertBattin` | both | any, two branches each | elliptic and hyperbolic |
| `lambertGauss` | both | 0 | elliptic |

`lambertUniVar` is the reference solver. Battin iterates without a bracket, so it can stop without an answer.

Every solver propagates its solution with `kepler` and returns `ok` only if it reaches the target with a relative error below 1e-6. Otherwise the status gives the reason and the velocities are `NaN`. A transfer of 180 degrees is always an error, because two aligned positions do not define a plane.

Distances are in km, times in s, angles in rad and `mu` in km^3/s^2. All vectors use one inertial frame centred on the body.

### Transfers from JSON files

`solveTransfer('request.json', 'result.json')` solves one Lambert transfer with `lambertUniVar`. See [File formats](#file-formats).

### Transfer timing and ΔV optimization

`optimizationSimplex.m` and `costDeltaV.m` provide a custom simplex-based search over transfer timing/cost. `computeTBI.m` gives rough multi-revolution times that do not depend on the geometry.

### Two-body propagation

`kepler.m` propagates elliptic, parabolic and hyperbolic orbits forwards and backwards. Tests compare it with `ode113`: positions agree within 1 m after several revolutions. `runDemo.m` supplies a minimal command-line-compatible demonstration independent of the Live Script.

### Zonal perturbation exploration

`zonalEquationMotion.m` supports numerical propagation with Earth zonal-harmonic terms used by the project to explore J2/J3 effects against a two-body reference. The axis of the body is `z`. Tests compare both terms with the numerical gradient of their potentials.

### Live engineering demonstration

`LEVI.mlx` is the richer interactive demonstration containing multi-solver comparisons, optimization cases, and plotting. It is retained as a presentation/analysis layer rather than the only executable entry point.

## NEXUS integration

LEVI owns orbital-mechanics calculations and remains independently executable. Repository-level adapters under `../integration/` build `nexus.trajectory_request.v1` from upstream stellar and communication state, and turn it into a request for `solveTransfer`. The standalone LEVI release deliberately contains no NEXUS-specific integration scripts.

This replaces the earlier pattern of embedding SCALE-like, BEAM-like, or sibling-specific proxy logic inside MATLAB scripts.

## Reproducibility

Use the scriptable `runDemo.m` and MATLAB tests for clean-start regression rather than relying only on the execution state embedded in `LEVI.mlx`.

Cross-project analyses should preserve the producer input file, MATLAB release, numerical parameters, and Git commit/tag used. Stochastic compatibility scripts should record their configured seed when applicable.

## MATLAB requirements

The core project is MATLAB code and uses standard numerical functions including ODE integration. No external toolbox is intentionally required for the basic two-body/Lambert core documented here.

LEVI needs R2021b or newer. CI runs the tests on R2021b, R2024a and the latest release, on Linux, and on R2024a on Windows and macOS. `testCode.m` only runs on R2024a, because the rules of the code analyzer change between releases.

## Repository structure

```text
LEVI/
├── README.md, CHANGELOG.md, VERSION
├── brand/logo.svg
├── src/
│   ├── solveTransfer.m            Transfer from a JSON request
│   ├── lambertUniVar.m            Universal-variable Lambert solver
│   ├── lambertGauss.m             Gauss Lambert solver
│   ├── lambertBattin.m            Battin Lambert solver
│   ├── battinK.m, battinXi.m      Continued fractions of Battin
│   ├── lambertHodograph.m         Velocities from the hodograph
│   ├── lambertMinEnergy.m         Minimum-energy transfer
│   ├── arrivesAtTarget.m          Check shared by the Lambert solvers
│   ├── kepler.m                   Two-body propagation
│   ├── findC2C3.m                 Stumpff functions
│   ├── elementsToState.m          Orbital elements to position and velocity
│   ├── zonalEquationMotion.m      Equation of motion with J2 and J3
│   ├── optimizationSimplex.m      Search of the departure and arrival times
│   ├── costDeltaV.m               Cost of that search
│   └── computeTBI.m               Rough times of multi-revolution transfers
├── examples/
│   ├── LEVI.mlx                   Interactive Live Script
│   └── runDemo.m                  Demonstration for the command line
└── tests/
    ├── testCode.m                 No issue in the MATLAB code analyzer
    ├── testSmoke.m                Smoke tests
    ├── testSolvers.m              Checks against independent references
    ├── testDesign.m               Minimum energy, hodograph and timing search
    └── testTransfer.m             JSON interface, against published examples
```

## Usage

From MATLAB, execute the reproducible demonstration:

```matlab
run('LEVI/examples/runDemo.m')
```

For interactive analysis, open `examples/LEVI.mlx`.

Solve a transfer from a terminal:

```bash
matlab -batch "addpath('LEVI/src'); solveTransfer('request.json', 'result.json');"
```

## File formats

A request is a JSON object. Unknown fields are errors.

```json
{
  "schema": "levi.transfer_request.v1",
  "mu_km3_s2": 398600.4418,
  "time_of_flight_s": 4560,
  "direction": "short",
  "departure": {"position_km": [15945.34, 0, 0]},
  "arrival": {"position_km": [12214.83899, 10249.46731, 0]}
}
```

| Field | Required | Meaning |
| --- | --- | --- |
| `schema` | yes | `levi.transfer_request.v1` |
| `mu_km3_s2` | yes | Gravitational parameter of the central body, above 0 |
| `time_of_flight_s` | yes | Time between both positions, above 0 |
| `direction` | yes | `short` for a transfer angle below 180 degrees, `long` for one above |
| `departure`, `arrival` | yes | One of the two forms below |
| `revolutions` | no, 0 | Complete revolutions before the arrival |
| `branch` | no, `L` | Low (`L`) or high (`H`) energy solution when `revolutions` is above 0 |
| `request_id` | no | Copied to the result |

Each endpoint is either a state or a closed orbit, and both use the same inertial frame:

- `position_km`, with an optional `velocity_km_s` of the body there;
- `semimajor_axis_km`, `eccentricity`, `inclination_deg`, `raan_deg`, `argument_of_periapsis_deg` and `true_anomaly_deg`, all of them. The arrival anomaly is the one at the arrival time.

The result has the schema `levi.transfer.v1`:

| Field | Meaning |
| --- | --- |
| `levi_version`, `solver`, `iterations` | What computed it |
| `status` | `ok`, or the reason why there is no solution |
| `departure_position_km`, `arrival_position_km` | Endpoints |
| `departure_velocity_km_s`, `arrival_velocity_km_s` | Velocities on the transfer |
| `semimajor_axis_km` | Of the transfer, negative for a hyperbola |
| `arrival_error_km` | Distance to the target after propagating the solution with `kepler` |
| `departure_delta_v_km_s`, `arrival_delta_v_km_s`, `total_delta_v_km_s` | Change of velocity at each end and their sum |

A number that is not available is `null`: everything that depends on the velocities without a solution, and the changes of velocity when an endpoint has none. An invalid request is the error `LEVI:request` and writes no file.

## Stability

LEVI 1.x keeps these stable:

- `solveTransfer` and both file formats. A later version may add fields to the result;
- the signatures, units and status `ok` of `lambertUniVar`, `lambertBattin`, `lambertGauss`, `kepler`, `elementsToState` and `zonalEquationMotion`.

The other functions, `runDemo.m` and `LEVI.mlx` may change. The text of a failure status may change too, so compare it only with `ok`.

## Tests and CI

Run the MATLAB tests from the repository root with:

```matlab
addpath('LEVI/src');
results = runtests('LEVI/tests');
assertSuccess(results);
```

`.github/workflows/levi.yml` uses MATLAB Actions to execute the test suite on a clean runner.

## Important modeling assumptions

- The Lambert implementations solve idealized boundary-value problems and must be checked for the intended geometry/time-of-flight branch.
- `runDemo.m` uses a two-body Earth reference and is a smoke demonstration, not an orbit-determination scenario.
- J2/J3 studies are limited to the force model implemented in `zonalEquationMotion.m`.
- NEXUS adapters are repository-level consumers/producers; the standalone LEVI release contains no sibling-model proxy implementations.
- LEVI is an engineering study suite, not flight-certified GNC/FDS software.
