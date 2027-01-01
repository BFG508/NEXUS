# Common guide for AI assistants

This document collects the shared instructions for **NEXUS**. Read it in full before you change the repository, then read the documentation of the affected project. The entry points are [AGENTS.md](AGENTS.md), [CLAUDE.md](CLAUDE.md) and [GEMINI.md](GEMINI.md).

## Context and scope

- Resolve every path from the repository root, even if the task starts in a subdirectory.
- Check which tools, runtimes, network access and permissions the session has. Do not assume them.
- Never claim that you read a file or ran a command when you did not.
- The owner's explicit instructions win over this guide. The guide never widens your permissions.
- A planning request does not authorize implementing milestones, committing or publishing.

## Where things are

| Area | Place |
| --- | --- |
| Eleven independent projects, each with its own `README.md` and `VERSION` | `AEGIS/` (Rust), `ASTRA/`, `EDEN/`, `ETHOS/` (Julia), `ATLAS/` (Swift), `BEAM/` (Python), `GAIA/` (R), `HERMES/` (Go), `LEVI/` (MATLAB), `SCALE/` (Scala), `SPARTAN/` (COBOL and Rust) |
| Contracts, adapters, policies and scenarios between projects | [integration/](docs/INTEGRATION.md) |
| Packaging, release and structure checks | [scripts/](docs/CI_CHECKS.md#repository-tools) |
| Architecture and ownership of each domain | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| Map from changed files to checks | [docs/CI_CHECKS.md](docs/CI_CHECKS.md) |
| Audit and scope of each 1.0 | [docs/AUDIT_1_0.md](docs/AUDIT_1_0.md) |
| Release rules | [docs/RELEASES.md](docs/RELEASES.md) |
| Vendored anti-slop skills | `submodules/skills/` |

## Language

- Talk to the owner in Spanish from Spain, unless they ask for another language.
- Write everything in the repository in English: code, comments, file names, documentation and commits.

## Anti-slop skills

They are Git submodules. Read the one that applies before you start.

| When | Skill |
| --- | --- |
| Writing or editing prose | `submodules/skills/cursor-plugins/pstack/skills/unslop/SKILL.md` |
| Reviewing how a screen looks and behaves | `submodules/skills/unslop-anything/skills/unslop-anything/SKILL.md` |
| Designing or reworking an interface | `submodules/skills/unslop-ui/skills/unslop/SKILL.md` |

Three more skills help with one part of an interface each. They are optional.

| When | Skill |
| --- | --- |
| Labels, instructions, errors and empty states | `submodules/skills/taste-skill/skills/taste-copywriting/SKILL.md` |
| Interaction feedback, spacing and motion | `submodules/skills/make-interfaces-feel-better/skills/make-interfaces-feel-better/SKILL.md` |
| Layout, typography and hierarchy | `submodules/skills/demolab/skills/gemini-frontend-design/SKILL.md` |

The interface skills only apply to the GAIA dashboard and the ATLAS app. If the folders are empty, run `git submodule update --init --depth 1 -- submodules/skills`. Read what changed in a skill before you commit a newer version of it, because assistants follow it. Nothing in the projects, the tests or the releases may depend on a submodule.

## Working rules

- Run `git status --short` before you edit. Keep changes that are not yours.
- Commit, push, tag or publish only when the owner asks.
- Keep each change inside its project, unless it changes a contract in `integration/` or a rule of the whole repository. Projects never import the code of another project.
- Repository tools and integration code, in `scripts/` and `integration/`, are written in Rust. Python only belongs inside BEAM.
- `unsafe` is forbidden in every `.rs` file. Each `Cargo.toml` has `unsafe_code = "forbid"`, and nobody removes it.
- Keep the projects working on Linux, Windows and macOS, and the interfaces from 320 pixels of width. State the oldest supported version of each language and test it.
- There is one `.gitignore` and one `LICENSE`, both at the root. `nexus-tools preflight` rejects others inside the projects.
- Never stage local assistant, cloud, environment, cache, binary or release output directories.
- A test for a bug must fail with the code before the fix.
- State units, reference frames, valid ranges and tolerances for every numerical change, and compare it with an independent reference.
- Do not present a proxy, a simulation or a scenario policy as a scientific result.
- Published tags and release assets are immutable. Releases are append-only, with explicit UTC dates.

## Checks before a commit

1. Map the changed files to the checks of the project, the repository and the integration layer with [docs/CI_CHECKS.md](docs/CI_CHECKS.md). The workflow YAML is the source of truth.
2. Look at the recent GitHub runs and failures of those workflows before you start, with the GitHub Actions extension or `gh`.
3. Run the affected checks locally, with the runtime versions, working directories, environment variables, dependencies and LFS files of CI. If an interface changes, check its producer and its consumer.
4. Run these from the root:

   ```bash
   cargo run --quiet --manifest-path scripts/Cargo.toml -- preflight
   cargo test --manifest-path scripts/Cargo.toml
   git diff --check
   ```

5. Inspect the staged paths.
6. Report the commands, their results and the checks that did not run. A syntax check, a fixture, a mock or a skipped test is not native, runtime or interface validation. GitHub is not the first place to test code.
7. After an authorized push, verify the GitHub results of that commit before publishing. An earlier success only counts for unchanged inputs.

Validate ATLAS on Linux. Parsing the SwiftUI sources does not prove that the app compiles or looks right. The `macos` job of CI compiles it.

## Maintaining this guide

Change the shared rules here and keep the three entry files short.
