//! Repository checks and release packaging for NEXUS.
//!
//! Nothing here belongs to a project. Standalone releases do not include it.

pub mod compatibility;
pub mod isolation;
pub mod package;
pub mod preflight;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub type Result<T> = std::result::Result<T, String>;

/// Every independent project, in alphabetical order.
pub const PROJECTS: [&str; 11] = [
    "AEGIS", "ASTRA", "ATLAS", "BEAM", "EDEN", "ETHOS", "GAIA", "HERMES", "LEVI", "SCALE",
    "SPARTAN",
];

/// State of assistants, editors and cloud tools. It never leaves the machine.
pub const LOCAL_STATE: [&str; 13] = [
    ".awx",
    ".aws",
    ".agent",
    ".agents",
    ".agentws",
    ".codex",
    ".claude",
    ".cursor",
    ".gemini",
    ".hermes",
    ".windsurf",
    ".opencode",
    ".continue",
];

/// Root of the repository that this crate was built from.
pub fn repository_root() -> PathBuf {
    // Cargo sets the variable again when it runs the program. That value is right
    // even if several checkouts share one build directory.
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
        .parent()
        .expect("the crate lives in scripts/")
        .to_path_buf()
}

pub fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// `VERSION` of a project, checked as `MAJOR.MINOR.PATCH`.
pub fn version_of(root: &Path, project: &str) -> Result<String> {
    let version = read_text(&root.join(project).join("VERSION"))?
        .trim()
        .to_string();
    let parts: Vec<&str> = version.split('.').collect();
    let number = |part: &&str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if parts.len() != 3 || !parts.iter().all(number) {
        return Err(format!("{project}: VERSION is not SemVer: {version:?}"));
    }
    Ok(version)
}

/// Run `git ls-files` and return paths relative to `root`, sorted.
pub fn git_files(root: &Path, arguments: &[&str]) -> Result<Vec<PathBuf>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .args(arguments)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "git lists a path that is not UTF-8".to_string())?;
    let mut paths: Vec<PathBuf> = text
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}
