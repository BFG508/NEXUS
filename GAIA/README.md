<p><img src="brand/logo.svg" alt="GAIA logo" width="96"></p>

# G.A.I.A. 🌌

**G**alactic **A**strobiology & **I**nteractive **A**nalysis

GAIA is an exploratory R/Shiny framework for processing exoplanet catalog data, computing habitability/biology/chemistry proxies, and presenting the resulting state through an interactive dashboard. Scientific calculations are separated into modular R files while the Shiny application provides the visualization and interaction layer.

The project is intended for astrobiology exploration and software experimentation. Several outputs are deliberately simplified proxies: GAIA does not claim that its Earth Similarity Index, extremophile classes, simulated atmospheres, biosignature flags, or Drake-equation scenarios are observational detections or validated predictions of life.

## Core capabilities

### Exoplanet ETL pipeline

`scripts/process_data.R` normalizes the repository sample or a downloaded NASA Exoplanet Archive payload into the fields required by the model layer. Missing observational fields remain `NA` rather than being silently synthesized. A file without the needed columns, with text where a number belongs, with a repeated planet or without any usable planet is an error, and the previous table stays in place.

`scripts/fetch_data.R` can download the current compact source-column subset used by the project. The large local source CSV is intentionally excluded from Git.

### Earth-similarity proxy

`src/astrobiology_models.R` computes the Earth Similarity Index of Schulze-Makuch et al. (2011) from radius, inferred density, escape velocity, and equilibrium temperature. Because the input field is equilibrium temperature, the Earth reference used by the current implementation is 255 K instead of the 288 K surface temperature of the paper. Each weight is divided by the four properties, as published. Mars gives 0.70 when its temperature ratio is the published one.

The returned `esi_global` is a modelling proxy for comparative exploration, not an observational habitability probability.

### Extremophile viability classification

`src/biology_models.R` adds 33 K to the equilibrium temperature, compares the result with the project's extremophile-limit table and assigns a thermal biosphere class such as psychrophile, mesophile, thermophile, or hyperthermophile.

The 33 K are the greenhouse effect of Earth. They are an assumption for every other planet, because the catalog has no surface temperatures. Change them with `greenhouse_offset_k`.

The classification uses temperature bounds and does not model pressure, solvent chemistry, radiation, geochemical energy sources, atmospheric retention, or evolutionary accessibility.

### Atmospheric and biosignature proxies

`src/chemistry_models.R` generates a hypothetical atmospheric gas set from the current biosphere class/ESI state and checks selected gas pairs against a small biosignature dictionary.

These atmospheres are simulated scenario state. A positive flag is not an observed atmosphere or confirmed biosignature.

### Drake-equation exploration

`src/drake_equation.R` multiplies the factors of the Drake equation. The dashboard has a slider for the planets where life appears (0.1 at the start) and another for the ones that evolve intelligence (0.01). The other factors are fixed: 100 thousand million stars, one planetary system per star, 0.2 habitable planets per system, 0.01 of the civilizations with detectable technology, and a civilization present in 1e-8 of the life of its planet. They are assumptions, not measurements.

### Interactive Shiny dashboard

`app/` exposes the processed catalog and model outputs through Shiny, Plotly, and DT. The UI is the exploration layer; scientific functions remain callable independently from the application.

## NEXUS integration

GAIA remains a standalone R/Shiny analysis project. Repository-level adapters under `../integration/` translate `nexus.stellar_system.v1` into the documented GAIA ETL columns and export GAIA habitability calculations as `nexus.habitability.v1`.

No integration code is shipped in the GAIA release. Cross-project transformations live at the monorepo boundary and must not silently change GAIA's scientific definitions.

## Reproducibility and data policy

The repository tracks:

- a small NASA-derived raw sample;
- biological/biosignature lookup tables;
- a processed fixture suitable for tests and dashboard startup;
- `renv.lock` for package restoration.

The full downloaded NASA source file is a local asset and is ignored by Git.

Restore the package environment with:

```r
renv::restore()
```

Then process either the repository sample or a newly downloaded payload. Record the source dataset/query date, `renv.lock`, and Git commit/tag for a reproducible analysis campaign.

## R requirements

GAIA CI uses R 4.3.3. A compatible R 4.3.x environment is the current target.

The environment is managed with `renv`; principal application/data packages include Shiny, dplyr/readr/tidyr, Plotly, DT, and testthat.

## Repository structure

```text
GAIA/
├── README.md, CHANGELOG.md, VERSION
├── renv.lock, renv/               Packages and their versions
├── brand/logo.svg                 brand/archive/ keeps the earlier logo of the dashboard
├── src/
│   ├── catalog.R                  Reading and checking of catalogs
│   ├── astrobiology_models.R      Earth Similarity Index
│   ├── biology_models.R           Thermal viability classes
│   ├── chemistry_models.R         Atmosphere and biosignature proxies
│   └── drake_equation.R           Drake equation
├── app/                           Shiny dashboard
├── scripts/
│   ├── fetch_data.R               NASA source downloader
│   └── process_data.R             ETL pipeline
├── data/
│   ├── raw/                       Small source fixtures and tables
│   └── processed/                 Processed table of the dashboard
└── tests/                         Catalog, model and dashboard tests
```

## Usage

From the GAIA directory:

```r
renv::restore()
```

On macOS with Homebrew, the `openssl` package needs OpenSSL 3. Run this in the terminal before you start R:

```bash
brew install openssl@3
export PKG_CONFIG_PATH="$(brew --prefix openssl@3)/lib/pkgconfig"
```

Optionally download the current compact NASA payload:

```r
source("scripts/fetch_data.R")
```

Process data:

```r
source("scripts/process_data.R")
```

Without the download step, the repository sample is used. From a shell, choose both files:

```bash
Rscript scripts/process_data.R --input=catalog.csv --output=clean.csv
```

Run tests:

```r
source("tests/run_tests.R")
```

Launch the application:

```r
shiny::runApp("app")
```

## Tests and CI

The `testthat` suite exercises the model functions and representative edge behavior. `.github/workflows/gaia.yml`:

- sets up R 4.3.3;
- restores the `renv` environment;
- runs the ETL pipeline on the repository fixture;
- executes `tests/run_tests.R`;
- opens the dashboard in Chrome, Edge, Firefox, Safari and an iPhone simulator with `tests/browser.R`, and keeps the screenshots.

`Rscript tests/browser.R firefox OUTPUT` does the same on your machine if `geckodriver` is installed.

A successful fixture/CI run verifies software behavior for the tested cases; it does not validate the underlying astrobiological hypotheses.

## Stability

GAIA 1.x keeps these stable:

- the functions `read_catalog`, `clean_catalog`, `calculate_esi`, `evaluate_extremophile_viability`, `evaluate_biosignatures` and `calculate_drake_equation`, with their arguments and the columns that they add;
- the input columns of the NASA Exoplanet Archive. `pl_name`, `pl_rade` (Earth radii) and `pl_eqt` (K) are required. `hostname`, `discoverymethod`, `disc_year`, `pl_orbper` (days), `pl_bmasse` (Earth masses), `st_teff` (K) and `sy_dist` (parsecs) are optional;
- the columns of the processed table, whose names carry the units;
- the options of `scripts/process_data.R`, which exits with an error if the catalog is not usable.

A 1.x release may add columns. The look and the texts of the dashboard may change. CI tests Linux, Windows and macOS with R 4.3.3 and the packages of `renv.lock`, and it opens the dashboard in Chrome, Edge, Firefox and Safari.

## Important modeling assumptions

- The ESI calculation uses equilibrium temperature consistently with an Earth equilibrium-temperature reference of 255 K.
- Thermal viability assumes the greenhouse effect of Earth on every planet. It is based on a compact extremophile-temperature table and does not represent a full biological survivability model.
- Simulated atmospheres are heuristic scenario outputs, not spectroscopic retrievals.
- Biosignature detection operates on simulated gas co-occurrence and therefore is not evidence of biological activity.
- Drake-equation parameters are user/scenario assumptions with large epistemic uncertainty.
- Missing catalog values remain missing; downstream consumers should not silently synthesize observational quantities.
- GAIA is an exploratory astrobiology/data-visualization prototype, not an observational pipeline or life-detection instrument model.
