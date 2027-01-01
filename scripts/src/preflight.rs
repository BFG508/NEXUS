//! Structural checks of the monorepo.

use crate::{git_files, read_text, version_of, Result, PROJECTS};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const SCHEMAS: [&str; 9] = [
    "communication_state.v1.schema.json",
    "eden_initialization.v1.schema.json",
    "habitability.v1.schema.json",
    "semantic_culture_profile.v1.schema.json",
    "society_state.v1.schema.json",
    "stellar_system.v1.schema.json",
    "stochastic_event.v1.schema.json",
    "tactical_state.v1.schema.json",
    "trajectory_request.v1.schema.json",
];

/// Checkout directories declared in `.gitmodules`, relative to the root.
pub fn submodules(root: &Path) -> Vec<PathBuf> {
    fs::read_to_string(root.join(".gitmodules"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.trim().strip_prefix("path")?.trim().strip_prefix('='))
        .map(|path| PathBuf::from(path.trim()))
        .collect()
}

/// `.git` entries that belong to neither the repository nor a submodule.
pub fn undeclared_git_metadata(root: &Path) -> Vec<PathBuf> {
    let mut allowed: BTreeSet<PathBuf> = submodules(root)
        .iter()
        .map(|path| root.join(path).join(".git"))
        .collect();
    allowed.insert(root.join(".git"));
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).into_iter().flatten().flatten() {
            let path = entry.path();
            if entry.file_name() == ".git" {
                if !allowed.contains(&path) {
                    found.push(path);
                }
            } else if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                pending.push(path);
            }
        }
    }
    found.sort();
    found
}

fn check_project(root: &Path, project: &str) -> Result<()> {
    let base = root.join(project);
    for required in ["README.md", "VERSION", "CHANGELOG.md"] {
        if !base.join(required).is_file() {
            return Err(format!("{project}: missing {required}"));
        }
    }
    for forbidden in ["LICENSE", ".gitignore"] {
        if base.join(forbidden).exists() {
            return Err(format!(
                "{project}: project-level {forbidden} must not exist"
            ));
        }
    }
    for forbidden in ["integration", "integrations"] {
        if base.join(forbidden).exists() {
            return Err(format!(
                "{project}: {forbidden}/ must live in the repository-level integration/"
            ));
        }
    }
    let version = version_of(root, project)?;
    let described = read_text(&base.join("CHANGELOG.md"))?
        .lines()
        .any(|line| line.starts_with("## ") && line.contains(&version));
    if !described {
        return Err(format!(
            "{project}: CHANGELOG.md has no entry for {version}"
        ));
    }
    let listed = read_text(&root.join("README.md"))?.lines().any(|line| {
        line.contains(&format!("| [{project}]({project}/README.md) |"))
            && line.ends_with(&format!("| {version} |"))
    });
    if !listed {
        return Err(format!("README.md does not list {project} {version}"));
    }
    if read_text(&base.join("README.md"))?.matches("```").count() % 2 != 0 {
        return Err(format!("{project}: unbalanced Markdown code fences"));
    }
    Ok(())
}

fn check_tracked(root: &Path) -> Result<()> {
    for path in git_files(root, &[])? {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let nested = path.components().count() > 1;
        if nested && (name == ".gitignore" || name == "LICENSE") {
            return Err(format!("nested {name}: {}", path.display()));
        }
        let first = path
            .iter()
            .next()
            .and_then(|part| part.to_str())
            .unwrap_or_default();
        // A file can still be in the index after its deletion.
        if name.ends_with(".py") && !PROJECTS.contains(&first) && root.join(&path).exists() {
            return Err(format!(
                "Python outside the projects: {} (repository tools are written in Rust)",
                path.display()
            ));
        }
    }
    for path in submodules(root) {
        if !path.starts_with("submodules") {
            return Err(format!("submodule outside submodules/: {}", path.display()));
        }
    }
    let stray = undeclared_git_metadata(root);
    if !stray.is_empty() {
        return Err(format!("nested .git metadata found: {stray:?}"));
    }
    Ok(())
}

/// The compiler rejects `unsafe` only if the crate forbids it.
pub fn check_rust(root: &Path) -> Result<()> {
    for path in git_files(root, &["--cached", "--others", "--exclude-standard"])? {
        let full = root.join(&path);
        if path.ends_with("Cargo.toml")
            && full.is_file()
            && !read_text(&full)?
                .lines()
                .any(|line| line == "unsafe_code = \"forbid\"")
        {
            return Err(format!(
                "{}: add unsafe_code = \"forbid\" under [lints.rust]",
                path.display()
            ));
        }
    }
    Ok(())
}

fn check_integration(root: &Path) -> Result<()> {
    let base = root.join("integration");
    for required in [
        "Cargo.toml",
        "Cargo.lock",
        "src",
        "contracts",
        "adapters",
        "policies",
        "scenarios/hermes_v0.1_smoke.yaml",
        "tests",
    ] {
        if !base.join(required).exists() {
            return Err(format!("integration: missing {required}"));
        }
    }
    let found: BTreeSet<String> = fs::read_dir(base.join("contracts"))
        .map_err(|error| format!("integration/contracts: {error}"))?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".schema.json"))
        .collect();
    let expected: BTreeSet<String> = SCHEMAS.iter().map(|name| name.to_string()).collect();
    if found != expected {
        return Err(format!(
            "integration schema set mismatch: expected {expected:?}, got {found:?}"
        ));
    }
    Ok(())
}

fn check_json(root: &Path) -> Result<()> {
    for path in git_files(root, &["--cached", "--others", "--exclude-standard"])? {
        let full = root.join(&path);
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
            && full.is_file()
        {
            serde_json::from_str::<serde_json::Value>(&read_text(&full)?)
                .map_err(|error| format!("invalid JSON {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// Run every check. The result is the version of each project.
pub fn run(root: &Path) -> Result<Vec<(&'static str, String)>> {
    for required in ["README.md", "LICENSE", ".gitignore"] {
        if !root.join(required).is_file() {
            return Err(format!("repository: missing {required}"));
        }
    }
    for project in PROJECTS {
        check_project(root, project)?;
    }
    check_tracked(root)?;
    check_integration(root)?;
    check_json(root)?;
    check_rust(root)?;
    PROJECTS
        .into_iter()
        .map(|project| Ok((project, version_of(root, project)?)))
        .collect()
}
