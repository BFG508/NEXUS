//! Isolated release ZIPs: one project plus the repository license.

use crate::{git_files, version_of, Result, LOCAL_STATE, PROJECTS};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Directories that Git may know but a release must not carry.
const SKIPPED_DIRECTORIES: [&str; 20] = [
    ".git",
    ".github",
    ".venv",
    "__pycache__",
    ".pytest_cache",
    "target",
    ".metals",
    ".bsp",
    ".scala-build",
    ".build",
    ".swiftpm",
    "xcuserdata",
    "DerivedData",
    ".Rproj.user",
    "library",
    "staging",
    "exports",
    "integration",
    "integrations",
    "node_modules",
];

const SKIPPED_NAMES: [&str; 12] = [
    ".gitignore",
    "LICENSE",
    ".DS_Store",
    "spartan_init.txt",
    "spartan_import.txt",
    "spartan_snapshot.txt",
    "spartan_tactical.dat",
    "steering_schedule.json",
    "jamming_profile.json",
    "combat_log.json",
    "nasa_exoplanets.csv",
    "Manifest.toml",
];

/// Releases that predate this packager. They are selected, never rebuilt.
const HISTORICAL: [(&str, &[&str]); 2] = [
    ("EDEN", &["0.1.0", "0.2.0"]),
    ("ETHOS", &["0.1.0", "0.1.1", "0.2.0", "1.0.0"]),
];

/// Whether a path, relative to its project, stays out of the release.
fn skipped(path: &Path) -> bool {
    let parts: Vec<&str> = path.iter().filter_map(|part| part.to_str()).collect();
    let name = parts.last().copied().unwrap_or_default();
    parts
        .iter()
        .any(|part| LOCAL_STATE.contains(part) || SKIPPED_DIRECTORIES.contains(part))
        || SKIPPED_NAMES.contains(&name)
        || [".pyc", ".class", ".o", ".obj"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
        || (parts.contains(&"results") && !["README.md", ".gitkeep"].contains(&name))
}

fn output_directory(root: &Path, project: &str) -> PathBuf {
    root.join("_release_assets/built").join(project)
}

#[cfg(unix)]
fn permissions(path: &Path) -> Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .permissions()
        .mode();
    Ok(if mode & 0o111 == 0 { 0o644 } else { 0o755 })
}

#[cfg(not(unix))]
fn permissions(_path: &Path) -> Result<u32> {
    Ok(0o644)
}

/// Build the ZIP of a project from the files that Git tracks.
///
/// Anything else in the directory, such as a local run or a cache, stays out.
/// The ZIP of the previous version is removed. Entries have a fixed date, so
/// equal sources give equal bytes.
pub fn build(root: &Path, project: &str) -> Result<PathBuf> {
    if !PROJECTS.contains(&project) {
        return Err(format!("unknown project {project}"));
    }
    let version = version_of(root, project)?;
    let prefix = format!("{project}-v{version}");
    let directory = output_directory(root, project);
    fs::create_dir_all(&directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    let output = directory.join(format!("{prefix}.zip"));
    let temporary = directory.join(format!("{prefix}.zip.tmp"));

    let file =
        File::create(&temporary).map_err(|error| format!("{}: {error}", temporary.display()))?;
    let mut archive = ZipWriter::new(file);
    let mut entries = 0;
    for path in git_files(root, &["--", project])? {
        let inside = path.strip_prefix(project).map_err(|e| e.to_string())?;
        if skipped(inside) {
            continue;
        }
        add(&mut archive, &root.join(&path), &prefix, inside)?;
        entries += 1;
    }
    if entries == 0 {
        return Err(format!("{project}: git tracks no files to package"));
    }
    add(
        &mut archive,
        &root.join("LICENSE"),
        &prefix,
        Path::new("LICENSE"),
    )?;
    archive
        .finish()
        .map_err(|error| format!("{}: {error}", temporary.display()))?;
    fs::rename(&temporary, &output).map_err(|error| format!("{}: {error}", output.display()))?;
    remove_stale(&directory, project, &output)?;
    Ok(output)
}

fn add(archive: &mut ZipWriter<File>, source: &Path, prefix: &str, inside: &Path) -> Result<()> {
    let content = fs::read(source).map_err(|error| format!("{}: {error}", source.display()))?;
    if content.starts_with(b"version https://git-lfs.github.com/") {
        return Err(format!(
            "{} is a Git LFS pointer; run git lfs pull first",
            source.display()
        ));
    }
    let name = inside
        .iter()
        .filter_map(|part| part.to_str())
        .collect::<Vec<_>>()
        .join("/");
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9))
        .last_modified_time(zip::DateTime::default())
        .unix_permissions(permissions(source)?);
    archive
        .start_file(format!("{prefix}/{name}"), options)
        .map_err(|error| format!("{name}: {error}"))?;
    archive
        .write_all(&content)
        .map_err(|error| format!("{name}: {error}"))
}

fn remove_stale(directory: &Path, project: &str, current: &Path) -> Result<()> {
    let entries =
        fs::read_dir(directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if path != current && name.starts_with(&format!("{project}-v")) && name.ends_with(".zip") {
            fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// Path of a preserved historical ZIP.
pub fn historical(root: &Path, project: &str, version: &str) -> Result<PathBuf> {
    let known = HISTORICAL
        .iter()
        .any(|(name, versions)| *name == project && versions.contains(&version));
    if !known {
        return Err(format!(
            "{project} v{version} is not a preserved historical release"
        ));
    }
    let path = root
        .join("_release_assets/historical")
        .join(project)
        .join(format!("{project}-v{version}.zip"));
    if !path.is_file() {
        return Err(format!(
            "missing historical release asset: {}",
            path.display()
        ));
    }
    Ok(path)
}
