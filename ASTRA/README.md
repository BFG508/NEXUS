<p><img src="brand/logo.svg" alt="ASTRA logo" width="96"></p>

# ASTRA
**A**strophysical **S**tochastic **T**errain **R**endering **A**rchitect

ASTRA is a Julia procedural-generation framework for building synthetic stellar systems, planetary environments, geology proxies, and speculative civilization initial conditions. It combines unit-aware physical calculations with stochastic generation and a set of NEXUS export adapters.

The project is intended for exploratory simulation and hard-science-fiction worldbuilding. Its stellar, planetary, geological, and sociological models use simplified relations and heuristics where identified; ASTRA is not a stellar-population synthesis code, a climate model, or a validated astrobiology model.

## Core capabilities

### Stellar generation

ASTRA generates main-sequence stars with linked mass, luminosity, radius, and effective temperature. The current implementation uses piecewise mass-luminosity scaling relations and the Stefan-Boltzmann relation to keep generated properties internally connected.

The generated temperature is mapped to the Morgan-Keenan O/B/A/F/G/K/M sequence. Stellar masses are drawn from a truncated log-normal procedural distribution concentrated toward lower masses. That distribution is deliberately a generation proxy and is not presented as a Salpeter, Kroupa, or Chabrier initial mass function.

Physical quantities use `Unitful.jl` so dimensional information is carried through the core calculations.

### Planetary systems and thermodynamics

`src/planets.jl` provides synthetic rocky-planet generation with:

- mass-radius scaling;
- semi-major axis and eccentricity generation;
- simple habitable-zone boundaries based on stellar luminosity;
- equilibrium-temperature estimation;
- stochastic greenhouse-heating increments;
- a simplified tidal-locking heuristic;
- sorted multi-planet system construction.

The habitable-zone and surface-temperature calculations are intentionally compact exploratory approximations rather than a coupled radiative-convective climate solution.

### Geology and atmosphere proxies

`src/geology.jl` derives surface gravity from generated mass/radius and assigns heuristic geological/atmospheric states. Current outputs include tectonic activity, atmospheric category, and resource-richness labels.

These classifications are procedural inference rules. They should not be interpreted as geophysical or atmospheric retrievals.

### Civilization inference

`src/culture_generator.jl` maps generated planetary boundary conditions into speculative civilization attributes used by ASTRA's narrative/system-generation layer and selected NEXUS adapters.

Planets between 250 K and 360 K can hold a civilization. Other planets have a 1% chance of a post-biological one.

The cultural layer is a synthetic inference engine, not an empirical sociology model.

### Sector generation and visualization

`scripts/generate_sector.jl` is the command-line entry point for deterministic seeded sector generation. `examples/orbital_mechanics.jl` provides an interactive visualization/demo path, while `src/ui_render.jl` contains text rendering helpers.

## NEXUS integration

ASTRA owns stellar-system generation only. The standalone project release contains no NEXUS adapter code. Repository-level adapters under `../integration/` can execute ASTRA and export `nexus.stellar_system.v1`, which is consumed by GAIA/LEVI translators without modifying ASTRA internals.

This separation is deliberate: ASTRA remains independently executable, while versioned NEXUS contracts define cross-project compatibility.

## Reproducibility

Every generator accepts an `rng` keyword. With the same code, dependencies and seed, a system always has the same planets, geology and civilizations. Summaries and maps only read the system and never draw random numbers.

Example:

```bash
julia --project=. scripts/generate_sector.jl 10 --seed 42
```

Dependency versions are managed through Julia's project environment. For release or campaign reproducibility, record the Julia version, project state, seed, and Git commit/tag used.

## Julia requirements

ASTRA targets Julia 1.10+ and uses the project environment declared by `Project.toml`.

Restore dependencies with:

```bash
cd ASTRA
julia --project=. -e 'using Pkg; Pkg.instantiate()'
```

Core dependencies include `Unitful.jl`, `Distributions.jl`, `DataFrames.jl`, and `Plots.jl`.

## Repository structure

```text
ASTRA/
├── README.md, CHANGELOG.md, VERSION
├── Project.toml
├── brand/logo.svg
├── src/
│   ├── astra.jl                  Main module and public names
│   ├── stars.jl                  Stellar generation and classification
│   ├── planets.jl                Planets and their temperatures
│   ├── geology.jl                Geology and atmosphere proxies
│   ├── culture_generator.jl      Civilizations
│   └── ui_render.jl              Text summaries and maps
├── scripts/generate_sector.jl    Sector from a seed
├── examples/orbital_mechanics.jl Exploration of the stellar relations
└── test/runtests.jl              Tests
```

## Usage

Generate ten systems:

```bash
cd ASTRA
julia --project=. scripts/generate_sector.jl 10 --seed 42
```

Explore the visualization/demo script with:

```bash
julia --project=. examples/orbital_mechanics.jl
```

## Tests and CI

Run the Julia test suite with:

```bash
julia --project=. -e 'using Pkg; Pkg.test()'
```

`.github/workflows/astra.yml` restores the Julia environment and runs the package tests on a clean Ubuntu runner.

The suite compares the stellar relations with measured stars, and planet temperatures with the Solar System. The luminosity law is within 60% and the radius law within 25% of those stars.

## Stability

ASTRA 1.x keeps these stable:

- the module name `astra` and its exported functions and types. Fields with units use `Unitful`. Fields that end in `_solar` are in solar units;
- the generator: with the same Julia minor version and the same dependency versions, a seed gives the same system in every 1.x release. A correction of a wrong result is the only exception, and the changelog says so;
- the arguments of `scripts/generate_sector.jl`.

The printed summaries, the map and the demo may change. Julia may change its random streams between minor versions, so record the version with the seed. CI tests Linux, Windows and macOS with the latest Julia 1.x, and Linux with Julia 1.10.

## Important modeling assumptions

- The stellar-mass generator is a truncated log-normal procedural proxy, not a measured Galactic IMF model.
- Habitable-zone boundaries use a simple luminosity square-root scaling.
- Planetary greenhouse heating, tidal locking, geology, atmosphere, and resource states use simplified heuristic models.
- Civilization attributes are speculative generated state, not empirical sociological predictions.
- NEXUS adapters are external to ASTRA and consume the documented ASTRA core/API rather than shipping inside the project.
- ASTRA is an exploratory simulation/worldbuilding framework, not an astrophysical or astrobiological qualification tool.
