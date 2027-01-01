# NEXUS architecture

NEXUS has eleven projects that run on their own, and one integration layer that connects them. No project imports the code of another, and no release contains integration code.

## Who owns what

| Project | Owns |
|---|---|
| AEGIS | Reliability, availability, fault trees and fault detection coverage |
| ASTRA | Stars, planets, geology and the first conditions of civilizations |
| ATLAS | Reading, checking and showing the records of a run |
| BEAM | Steering and array factor of ideal antenna arrays |
| EDEN | Societies of agents, evolutionary games and invasion tests |
| ETHOS | Texts, their sources, and how the use of a concept changes |
| GAIA | Exoplanet catalogs and habitability proxies |
| HERMES | Order of execution, processes, logs, hashes and run records |
| LEVI | Orbit propagation and Lambert transfers |
| SCALE | Dice, random state changes and their controllers |
| SPARTAN | The stored state of a fleet |

HERMES and ATLAS have no scientific model. HERMES knows steps, processes and files. ATLAS knows the run records of HERMES, and does not interpret the files of a run.

## Rules for an adapter

Everything between two projects lives in `integration/`. An adapter may:

1. run a program through its documented interface;
2. translate its output into a versioned contract;
3. translate a contract into the documented input of another program;
4. apply a policy file, and leave a record of what the policy did.

It must not compute what a project owns and present it as the result of that project.

## Policies

There is no scientific relation between most of these domains. A policy is a separate file that says how a value of one becomes a value of another, in which units and between which limits. Each example says that it is a scenario choice. This keeps the assumption visible and lets the reader change it.

## Contracts

The contracts are JSON Schema files in `integration/contracts/`, with their own versions. A project can release a new version without changing a contract if its files stay compatible. [INTEGRATION.md](INTEGRATION.md) lists them, with the commands and the scenarios.

ATLAS and HERMES share the format `hermes.run_manifest.v1`. A run folder has `manifest.json`, `telemetry.jsonl`, `artifacts/` and `logs/`.

## Releases

The release of a project has its folder and the license. The packager rejects integration code inside a ZIP. The publisher creates a commit with only that project for each tag, so the source archives of GitHub contain nothing else. Published tags never move. [RELEASES.md](RELEASES.md) has the rules.
