# Repository maintenance tools

These tools belong to the NEXUS repository and its CI. They are not included in standalone project releases. They need stable Rust 1.80 or later and Git.

Run a command from the repository root:

```bash
cargo run --quiet --manifest-path scripts/Cargo.toml -- COMMAND
```

| Command | Purpose | Used by |
|---|---|---|
| `preflight` | Check the structure: required files, versions, changelogs, JSON, schemas, submodules and project boundaries. | Repository CI. |
| `package PROJECT` or `package all` | Build isolated release ZIPs in `_release_assets/built/` from the files that Git tracks. | Publisher and integration CI. |
| `package PROJECT --historical VERSION` | Print the path of a preserved EDEN or ETHOS ZIP. It builds nothing. | Maintainers. |
| `check-isolation [ZIP ...]` | Reject integration code, Git metadata and local assistant or cloud state in release ZIPs. | Publisher and integration CI. |
| `check-hermes-atlas --hermes PATH --atlas PATH` | Run both executables together: a successful run, a failed one and a malformed manifest. | Integration CI. |

| Script | Purpose |
|---|---|
| `publish_github_releases.sh` | Publish new isolated releases with explicit commit and tag dates. See `docs/RELEASES.md`. |
| `replace_github_releases.sh` | Refuse the retired destructive command and point to the publisher. |

A release needs its files in Git. The packager ignores untracked files, and it stops if a dataset is still a Git LFS pointer.

Test the tools with `cargo test --manifest-path scripts/Cargo.toml`.
