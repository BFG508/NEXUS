#!/usr/bin/env bash
# Publish NEW project-only GitHub releases without deleting or rewriting history.
#
# Usage:
#   bash scripts/publish_github_releases.sh --execute PROJECT[=VERSION][@UTC_DATE] [...]
#   bash scripts/publish_github_releases.sh --pending
#
# Examples:
#   bash scripts/publish_github_releases.sh --execute AEGIS
#   bash scripts/publish_github_releases.sh --execute \
#     BEAM@2026-12-12T12:00:00Z \
#     LEVI@2026-12-13T12:00:00Z
#
# Existing releases are immutable: if a GitHub release already exists, it is
# skipped; if only its remote tag exists, publication stops rather than deleting
# or retargeting the tag.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROJECTS=(AEGIS ASTRA ATLAS BEAM EDEN ETHOS GAIA HERMES LEVI SCALE SPARTAN)

tools() {
  cargo run --locked --quiet --manifest-path "$ROOT/scripts/Cargo.toml" -- "$@"
}

usage() {
  cat <<'EOF'
Usage:
  bash scripts/publish_github_releases.sh --execute PROJECT[=VERSION][@UTC_DATE] [...]
  bash scripts/publish_github_releases.sh --pending

--pending publishes every release of docs/RELEASES.md that GitHub does not have,
from the last row to the first and from the preserved ZIP files. It checks their SHA-256 first.

PROJECT must be an active NEXUS project. Without VERSION, the release is built
from the current sources. With VERSION, it is the ZIP preserved in
_release_assets/historical/PROJECT/. UTC_DATE is optional and, when given,
must be an ISO-8601 Git date such as 2026-09-09T12:00:00Z. Supplying explicit
separate dates is recommended when several releases must have a defined visual
chronology on GitHub.

This script is append-only. It never deletes a GitHub release or remote tag.
EOF
}

case "${1:-}" in
  --execute) shift ;;
  --pending)
    [[ "$#" -eq 1 ]] || { usage; exit 2; }
    (cd "$ROOT/_release_assets/historical" && sha256sum --check --quiet --strict SHA256SUMS)
    mapfile -t pending < <(
      sed -nE 's/^\| ([0-9-]{10}) \| `[a-z]+-v[0-9.]+` \| ([A-Z]+) v([0-9.]+) \|$/\2=\3@\1T12:00:00Z/p' \
        "$ROOT/docs/RELEASES.md" | tac
    )
    set -- "${pending[@]}"
    ;;
  *) usage; exit 2 ;;
esac

[[ "$#" -gt 0 ]] || { usage; exit 2; }
[[ -z "$(git status --porcelain)" ]] || {
  echo "ERROR: working tree is not clean"
  git status --short
  exit 1
}

gh auth status >/dev/null
git fetch origin --tags

is_project() {
  local candidate="$1" p
  for p in "${PROJECTS[@]}"; do
    [[ "$candidate" == "$p" ]] && return 0
  done
  return 1
}

create_isolated_commit() {
  local asset="$1" tag="$2" sort_date="$3"
  local temp index worktree tree commit top_count top

  temp="$(mktemp -d)"
  index="$(mktemp)"
  rm -f "$index"

  unzip -q "$asset" -d "$temp"
  top_count="$(find "$temp" -mindepth 1 -maxdepth 1 -printf '%f\n' | wc -l)"
  [[ "$top_count" -eq 1 ]] || {
    echo "ERROR: $asset has multiple top-level entries"
    rm -rf "$temp" "$index"
    exit 1
  }

  top="$(find "$temp" -mindepth 1 -maxdepth 1 -printf '%f\n')"
  worktree="$temp/$top"
  [[ -d "$worktree" ]] || {
    echo "ERROR: $asset top-level entry is not a directory"
    rm -rf "$temp" "$index"
    exit 1
  }

  GIT_INDEX_FILE="$index" GIT_WORK_TREE="$worktree" git read-tree --empty
  GIT_INDEX_FILE="$index" GIT_WORK_TREE="$worktree" git add -A
  tree="$(GIT_INDEX_FILE="$index" git write-tree)"
  commit="$(
    printf 'Standalone release tree for %s\n' "$tag" |
      GIT_AUTHOR_DATE="$sort_date" \
      GIT_COMMITTER_DATE="$sort_date" \
      git commit-tree "$tree"
  )"

  rm -rf "$temp" "$index"
  printf '%s' "$commit"
}

# The last row of the chronology is the newest release, whatever is published last.
newest_tag="$(sed -nE 's/^\| [0-9-]{10} \| `([a-z]+-v[0-9.]+)` \|.*/\1/p' "$ROOT/docs/RELEASES.md" | tail -n 1)"

for spec in "$@"; do
  if [[ "$spec" == *@* ]]; then
    project="${spec%%@*}"
    sort_date="${spec#*@}"
  else
    project="$spec"
    sort_date="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  fi

  version=""
  if [[ "$project" == *=* ]]; then
    version="${project#*=}"
    project="${project%%=*}"
  fi

  is_project "$project" || {
    echo "ERROR: unknown project '$project'"
    printf 'Valid projects:'
    printf ' %s' "${PROJECTS[@]}"
    printf '\n'
    exit 1
  }

  preserved="$version"
  [[ -n "$version" ]] || version="$(tr -d '[:space:]' < "$ROOT/$project/VERSION")"
  [[ -n "$version" ]] || { echo "ERROR: empty VERSION for $project"; exit 1; }

  lower_project="$(printf '%s' "$project" | tr '[:upper:]' '[:lower:]')"
  tag="${lower_project}-v${version}"
  title="$project v$version"

  if gh release view "$tag" >/dev/null 2>&1; then
    echo "[EXISTS] GitHub release $tag already exists; leaving it unchanged."
    continue
  fi

  if git ls-remote --exit-code --tags origin "refs/tags/$tag" >/dev/null 2>&1; then
    echo "ERROR: remote tag $tag already exists but no GitHub release was found."
    echo "Refusing to delete, retarget, or overwrite an existing tag."
    exit 1
  fi

  if [[ -n "$preserved" ]]; then
    asset="$(tools package "$project" --historical "$version")"
  else
    echo "== Building $project v$version =="
    tools package "$project"
    asset="$ROOT/_release_assets/built/${project}/${project}-v${version}.zip"
  fi
  [[ -f "$asset" ]] || { echo "ERROR: missing $asset"; exit 1; }
  tools check-isolation "$asset"

  echo "== Publishing NEW release $tag =="
  commit="$(create_isolated_commit "$asset" "$tag" "$sort_date")"
  GIT_COMMITTER_DATE="$sort_date" git tag -a "$tag" "$commit" -m "$title"
  git push origin "refs/tags/$tag"

  notes="Standalone $title release. NEXUS integration code is maintained separately at repository level."
  latest=false
  [[ "$tag" != "$newest_tag" ]] || latest=true
  gh release create "$tag" "$asset" --verify-tag --latest="$latest" --title "$title" --notes "$notes"
  echo "[OK] Published $title without modifying existing release history."
done
