//! Check that a release ZIP holds one project and nothing local.

use crate::{Result, LOCAL_STATE};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 3] = ["integration", "integrations", ".git"];

pub fn check(path: &Path) -> Result<()> {
    let shown = path.display();
    let file = File::open(path).map_err(|error| format!("{shown}: {error}"))?;
    let archive = zip::ZipArchive::new(file).map_err(|error| format!("{shown}: {error}"))?;
    let names: Vec<&str> = archive
        .file_names()
        .filter(|name| !name.ends_with('/'))
        .collect();
    if names.is_empty() {
        return Err(format!("empty archive: {shown}"));
    }
    let top: BTreeSet<&str> = names
        .iter()
        .filter_map(|name| name.split('/').next())
        .collect();
    if top.len() != 1 {
        return Err(format!(
            "{shown}: expected one top-level project directory, got {top:?}"
        ));
    }
    for name in names {
        for part in name.split(['/', '\\']) {
            let part = part.to_lowercase();
            if part.is_empty() || part == ".." {
                return Err(format!("{shown}: unsafe path {name}"));
            }
            if FORBIDDEN.contains(&part.as_str()) || LOCAL_STATE.contains(&part.as_str()) {
                return Err(format!(
                    "{shown}: integration, repository or local metadata leaked into {name}"
                ));
            }
        }
    }
    Ok(())
}

/// Every ZIP below `_release_assets/built`, sorted.
pub fn built_archives(root: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let built = root.join("_release_assets/built");
    for project in fs::read_dir(&built).into_iter().flatten().flatten() {
        for entry in fs::read_dir(project.path()).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|extension| extension == "zip") {
                found.push(path);
            }
        }
    }
    if found.is_empty() {
        return Err(format!(
            "no release ZIPs in {}; run `package all` first",
            built.display()
        ));
    }
    found.sort();
    Ok(found)
}
