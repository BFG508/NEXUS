<p><img src=".github/assets/social-preview.png" alt="NEXUS: nine languages, eleven interconnected projects" width="100%"></p>

# NEXUS

**N**etwork of **E**xperimental e**X**plorations, **U**tilities and **S**ystems

NEXUS is a set of eleven scientific and engineering projects in nine languages. They cover stars, planets, orbits, antennas, reliability, societies, texts, dice and fleets. Each project works alone, with its own version, tests and release. Any two of them can also exchange data, through files that say how one value becomes another.

NEXUS is for study and experiments. It is not flight or operational software, and a run that ends without errors does not prove a scientific claim.

| | |
|:---:|:---:|
| ![The GAIA dashboard with the Earth similarity of 17 planets against their distance](brand/screenshots/gaia.png) | ![An ASTRA map of six planets around a G star, with the habitable zone in green](brand/screenshots/astra.png) |
| ![EDEN charts of the share of each doctrine, the cooperation rate and the population in every generation](brand/screenshots/eden.png) | ![BEAM patterns of an array of ten antennas in two planes](brand/screenshots/beam.png) |

## Projects

| | Project | What it does | Language | Version |
|:---:|:---|:---|:---|---:|
| <img src="AEGIS/brand/logo.svg" alt="" width="36"> | [AEGIS](AEGIS/README.md) | Reliability and availability of systems with redundancy, repair and fault trees | Rust | 1.0.0 |
| <img src="ASTRA/brand/logo.svg" alt="" width="36"> | [ASTRA](ASTRA/README.md) | Random star systems with planets, geology and civilizations | Julia | 1.0.0 |
| <img src="ATLAS/brand/logo.svg" alt="" width="36"> | [ATLAS](ATLAS/README.md) | Reads, checks and shows the records of a run, on the command line and in a macOS app | Swift | 1.0.0 |
| <img src="BEAM/brand/logo.svg" alt="" width="36"> | [BEAM](BEAM/README.md) | Steering and radiation patterns of ideal antenna arrays | Python | 1.0.0 |
| <img src="EDEN/brand/logo.svg" alt="" width="36"> | [EDEN](EDEN/README.md) | Societies of agents with four ethical doctrines that play evolutionary games | Julia | 1.0.0 |
| <img src="ETHOS/brand/logo.svg" alt="" width="36"> | [ETHOS](ETHOS/README.md) | How the use of a concept changes between groups of texts | Julia | 1.1.1 |
| <img src="GAIA/brand/logo.svg" alt="" width="36"> | [GAIA](GAIA/README.md) | How similar known exoplanets are to the Earth, with a dashboard | R | 1.0.0 |
| <img src="HERMES/brand/logo.svg" alt="" width="36"> | [HERMES](HERMES/README.md) | Runs programs in any language in the right order, and records inputs, outputs and hashes | Go | 1.0.0 |
| <img src="LEVI/brand/logo.svg" alt="" width="36"> | [LEVI](LEVI/README.md) | Orbit propagation and Lambert transfers with five solvers to compare | MATLAB | 1.0.0 |
| <img src="SCALE/brand/logo.svg" alt="" width="36"> | [SCALE](SCALE/README.md) | Dice expressions, exact means and random state changes | Scala | 1.0.0 |
| <img src="SPARTAN/brand/logo.svg" alt="" width="36"> | [SPARTAN](SPARTAN/README.md) | An indexed database of the state of a fleet | COBOL, Rust | 1.0.0 |

The README of each project has its installation, commands, file formats, tests and limits.

## Quick start

Install only the language of the project that you want. From the root of the repository:

| Project | Needs, or newer | Try it |
|:---|:---|:---|
| AEGIS | Rust 1.80 | `cargo run --manifest-path AEGIS/Cargo.toml -- analyze AEGIS/examples/example.toml` |
| ASTRA | Julia 1.10 | `julia --project=ASTRA ASTRA/scripts/generate_sector.jl 10 --seed 42` |
| ATLAS | Swift 5.9 | `swift run --package-path ATLAS atlas inspect ATLAS/examples/run_manifest.json` |
| BEAM | Python 3.9 | `cd BEAM && pip install ".[notebook]" && jupyter notebook examples/BEAM.ipynb` |
| EDEN | Julia 1.10 | `julia --project=EDEN EDEN/scripts/run_simulation.jl` |
| ETHOS | Julia 1.10 | `julia --project=ETHOS ETHOS/scripts/run_pipeline.jl` |
| GAIA | R 4.3 | `cd GAIA && Rscript -e 'shiny::runApp("app")'` |
| HERMES | Go 1.22 | `go -C HERMES run ./src/hermes plan ../integration/scenarios/native_chain.yaml` |
| LEVI | MATLAB R2021b | `matlab -batch "run('LEVI/examples/runDemo.m')"` |
| SCALE | JDK 11 and sbt | `cd SCALE && sbt "run roll --seed 42 4d6kh3"` |
| SPARTAN | GnuCOBOL 3 and Rust 1.74 | `cd SPARTAN && cargo run -- build` |

The Julia projects need `julia --project=PROJECT -e 'using Pkg; Pkg.instantiate()'` once, and GAIA needs `renv::restore()`.

Releases are standalone: the ZIP of a project has only that project and the license.

## How the projects connect

Eleven projects make 55 pairs, and each pair works without a third project:

| Pairs | How |
|---:|:---|
| 36 | `nexus-adapters link` reads the output of one project and writes the input of another. A policy file names each value, its scale and its limits |
| 9 | HERMES runs the program of AEGIS, ASTRA, BEAM, EDEN, ETHOS, GAIA, LEVI, SCALE or SPARTAN |
| 9 | `nexus-adapters record` describes the output of one of them in the format that ATLAS reads |
| 1 | ATLAS reads the runs of HERMES |

For example, the dice of SCALE can set the pointing error of an antenna in BEAM:

```bash
(cd SCALE && sbt "run roll --seed 42 --output /tmp/rolls.json 2d6")
cargo run --manifest-path integration/Cargo.toml -- link \
  integration/policies/link_scale_beam.example.json /tmp/rolls.json /tmp/request.json
(cd BEAM/src && python3 -m beam < /tmp/request.json)
```

One scenario runs every project in a chain:

```text
ETHOS -> ASTRA -> GAIA -> EDEN -> SCALE -> SPARTAN -> BEAM -> AEGIS
           |                                           |
           +-----------------> LEVI <------------------+
```

```bash
go -C HERMES run ./src/hermes run --runs-dir /tmp/runs --run-id chain ../integration/scenarios/native_chain.yaml
swift run --package-path ATLAS atlas artifacts --verify /tmp/runs/chain
```

The policies are scenario choices. No text makes a star heavier, and no planet rolls dice. They show that the data travels, not that one domain explains the other. [docs/INTEGRATION.md](docs/INTEGRATION.md) lists the contracts, the commands and the scenarios.

## Compatibility

| | Linux | Windows | macOS | Versions in the tests |
|:---|:---:|:---:|:---:|:---|
| AEGIS | Yes | Yes | Yes | Rust 1.80 and stable |
| ASTRA, EDEN, ETHOS | Yes | Yes | Yes | Julia 1.10 and the latest 1.x |
| ATLAS, command line | Yes | No | Yes | Swift 5.9, 6.0 and 6.1 |
| ATLAS, app | No | No | Yes | The macOS of GitHub. The app needs macOS 13 or newer |
| BEAM | Yes | Yes | Yes | Python 3.9 and 3.14 |
| GAIA | Yes | Yes | Yes | R 4.3.3 |
| HERMES | Yes | Yes | Yes | Go 1.22 and stable |
| LEVI | Yes | Yes | Yes | MATLAB R2021b, R2024a and the latest |
| SCALE | Yes | Yes | Yes | Java 11 and 21 |
| SPARTAN | Yes | With WSL | Not yet | GnuCOBOL 3, Rust 1.74 and stable |
| `integration/` | Yes | Yes | Yes | Rust 1.80 and stable |

"Yes" means that the tests passed there on GitHub, on 2027-01-01. Linux runs every version of the last column, and Windows and macOS run one of them. SPARTAN has a job for macOS, but GitHub cancelled it before it started.

The dashboard of GAIA adapts to screens from 320 to 1920 pixels of width and has larger controls for touch. Its tests pass in Chrome, Edge, Firefox, Safari and an iPhone simulator. Nobody has tried it on a real phone. Another device in the same network can open it if you start it with `shiny::runApp("app", host = "0.0.0.0", port = 7799)`.

## Limits

* ETHOS measures how words are used. A change in meaning is not evidence of a moral or historical cause.
* The doctrines and genomes of EDEN are parts of a model, not measurements of people.
* The similarity index of GAIA does not say that a planet has life. Its atmospheres and biosignatures are simulated.
* BEAM has ideal array factors, without noise, losses or coupling between antennas.
* LEVI solves two-body transfers. ASTRA uses simplified relations for stars and planets.
* ATLAS checks that files are complete and unchanged. It does not check their science.
* The app of ATLAS is experimental. It opens on macOS and its tests pass, but it has only been seen in pictures. The command line is the stable part.

## Tests

Each project has a GitHub workflow that runs its tests with its real language. Another one checks the contracts, runs the chain and links every pair. [docs/CI_CHECKS.md](docs/CI_CHECKS.md) says which checks a change needs. The checks of the repository are:

```bash
cargo run --quiet --manifest-path scripts/Cargo.toml -- preflight
cargo test --manifest-path integration/Cargo.toml
```

## Project layout

| Path | Contents |
|:---|:---|
| `AEGIS/` to `SPARTAN/` | The projects. Each has `src/`, its tests, `examples/`, `brand/`, `README.md`, `CHANGELOG.md` and `VERSION` |
| `integration/` | Contracts, adapters, policies and scenarios between projects, in Rust |
| `scripts/` | Repository checks and release packaging, in Rust |
| `docs/` | [Architecture](docs/ARCHITECTURE.md), [integration](docs/INTEGRATION.md), [checks](docs/CI_CHECKS.md), [releases](docs/RELEASES.md) and the [audit before 1.0](docs/AUDIT_1_0.md) |
| `brand/` | Logo, design proposals and screenshots |
| `submodules/skills/` | Writing and interface guides for AI assistants. No project needs them |
| [CONTRIBUTING.md](CONTRIBUTING.md), [AI.md](AI.md) | Rules for contributors and for AI assistants |

## Releases

Every project follows Semantic Versioning on its own. Tags look like `eden-v1.0.0`, and published releases never change. [docs/RELEASES.md](docs/RELEASES.md) has the full list with dates.

## License

[MIT](LICENSE).
