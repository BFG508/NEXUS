# NEXUS release policy

NEXUS is a monorepo whose projects are versioned and released independently using Semantic Versioning. Every active project maintains a local `VERSION` file; release tags use a project prefix.

## Release chronology

Releases are immutable. They appear on GitHub in this order because each one has an explicit date, always at 12:00:00 UTC. The dates give the order of the work; they are not the day of publication.

| Date | Tag | Title |
|---|---|---|
| 2026-08-26 | `beam-v0.1.0` | BEAM v0.1.0 |
| 2026-08-27 | `levi-v0.1.0` | LEVI v0.1.0 |
| 2026-08-28 | `spartan-v0.1.0` | SPARTAN v0.1.0 |
| 2026-08-29 | `gaia-v0.1.0` | GAIA v0.1.0 |
| 2026-08-30 | `scale-v0.1.0` | SCALE v0.1.0 |
| 2026-08-31 | `astra-v0.1.0` | ASTRA v0.1.0 |
| 2026-09-01 | `eden-v0.1.0` | EDEN v0.1.0 |
| 2026-09-02 | `eden-v0.2.0` | EDEN v0.2.0 |
| 2026-09-03 | `ethos-v0.1.0` | ETHOS v0.1.0 |
| 2026-09-04 | `ethos-v0.1.1` | ETHOS v0.1.1 |
| 2026-09-05 | `ethos-v0.2.0` | ETHOS v0.2.0 |
| 2026-09-06 | `ethos-v1.0.0` | ETHOS v1.0.0 |
| 2026-09-07 | `eden-v0.3.0` | EDEN v0.3.0 |
| 2026-09-08 | `ethos-v1.1.0` | ETHOS v1.1.0 |
| 2026-09-09 | `hermes-v0.1.0` | HERMES v0.1.0 |
| 2026-09-10 | `aegis-v0.1.0` | AEGIS v0.1.0 |
| 2026-09-11 | `atlas-v0.1.0` | ATLAS v0.1.0 |
| 2026-09-12 | `beam-v0.1.1` | BEAM v0.1.1 |
| 2026-09-13 | `levi-v0.1.1` | LEVI v0.1.1 |
| 2026-09-14 | `spartan-v0.1.1` | SPARTAN v0.1.1 |
| 2026-09-15 | `gaia-v0.1.1` | GAIA v0.1.1 |
| 2026-09-16 | `scale-v0.1.1` | SCALE v0.1.1 |
| 2026-09-17 | `astra-v0.1.1` | ASTRA v0.1.1 |
| 2026-09-18 | `eden-v0.3.1` | EDEN v0.3.1 |
| 2026-09-19 | `hermes-v0.1.1` | HERMES v0.1.1 |
| 2026-09-20 | `aegis-v0.1.1` | AEGIS v0.1.1 |
| 2026-09-21 | `atlas-v0.1.1` | ATLAS v0.1.1 |

A title has no descriptive suffix. A new release takes the day after the last one.

## Standalone artifact rule

A project release contains only that project plus a copy of the root MIT license. Integration code, sibling projects, monorepo workflows, local datasets, generated results, and repository tooling are excluded.

Build and verify all current assets (no historical ZIP inputs are needed):

```bash
cargo run --quiet --manifest-path scripts/Cargo.toml -- package all
cargo run --quiet --manifest-path scripts/Cargo.toml -- check-isolation
```

Each project builds the version in its `VERSION` file. The ZIP holds only files that Git tracks, so untracked local files cannot enter a release.

Generated ZIPs live under `_release_assets/built/PROJECT/PROJECT-vVERSION.zip`, with only the current `VERSION` retained for each project. A successful build removes older generated ZIPs for that project. For example, EDEN builds to `_release_assets/built/EDEN/EDEN-v0.3.1.zip`.

Immutable historical EDEN and ETHOS ZIPs live separately under `_release_assets/historical/PROJECT/`. They are ignored by Git and are not required by `all`. The explicit commands `cargo run --quiet --manifest-path scripts/Cargo.toml -- package EDEN --historical 0.1.0` and `... package ETHOS --historical 1.0.0` print the preserved archive path without adding it to `built/`.

For ETHOS v0.1.0, the preserved historical archive payload remains byte-for-byte unchanged. Only its outer release-asset filename is normalized to `ETHOS-v0.1.0.zip`.

## Append-only GitHub release publishing

GitHub automatically creates `Source code (zip)` and `Source code (tar.gz)` from the Git tree referenced by a release tag. Tagging a normal `main` commit would therefore expose the entire monorepo as the automatic source archive.

Published releases are protected. Current tooling **never deletes, retargets, or recreates those releases or their tags**.

Publish a new standalone release with:

```bash
bash scripts/publish_github_releases.sh --execute PROJECT[@UTC_DATE]
```

For example:

```bash
bash scripts/publish_github_releases.sh --execute \
  BEAM@2026-09-12T12:00:00Z \
  LEVI@2026-09-13T12:00:00Z
```

If a release already exists, the publisher leaves it unchanged.

The publisher:

1. requires a clean working tree and authenticated GitHub CLI;
2. reads the selected project's current `VERSION`;
3. refuses to modify an existing remote tag;
4. skips a release that already exists;
5. builds and verifies the standalone project ZIP;
6. creates an orphan synthetic Git commit from that project tree only;
7. creates and pushes a new annotated project tag; and
8. creates the corresponding GitHub Release.

When several new releases need an intentional visual chronology, pass a different explicit UTC date with each project specification. If no date is supplied, the current UTC time is used.

`scripts/replace_github_releases.sh` remains only as a compatibility safety guard. It exits without modifying GitHub and directs maintainers to the append-only publisher.

Do not publish a new release until `main` is pushed and the relevant CI is green.

## Historical lines

EDEN v0.1.0 and v0.2.0 are preserved historical artifacts and are published as `EDEN-v0.1.0.zip` and `EDEN-v0.2.0.zip`. ETHOS v0.1.0, v0.1.1, v0.2.0, and v1.0.0 are also preserved historical artifacts. Historical payloads are not rebuilt from the active development directories.

## Release checklist

Before publishing a new release:

1. confirm the project `VERSION`, tag, README, and changelog agree, and add the release to the chronology above;
2. require the project's native CI to pass;
3. require repository and integration CI to pass where the project participates in a contract;
4. build the release asset;
5. run `nexus-tools check-isolation`;
6. inspect the ZIP and, when the runtime is available, execute its clean-start test/example;
7. record SHA-256 for the asset if distributing it outside GitHub; and
8. only then create the new GitHub release; never rewrite an established release tag.
