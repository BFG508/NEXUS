use nexus_tools::{isolation, package, preflight, LOCAL_STATE};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A throwaway repository.
struct Repository(PathBuf);

impl Repository {
    fn new() -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("nexus-tools-{}-{id}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let repository = Self(root);
        repository.git(&["init", "--quiet"]);
        repository.write("LICENSE", "test license");
        repository
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn git(&self, arguments: &[&str]) -> bool {
        Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(arguments)
            .status()
            .unwrap()
            .success()
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(archive: &Path) -> Vec<String> {
    let archive = zip::ZipArchive::new(File::open(archive).unwrap()).unwrap();
    archive.file_names().map(String::from).collect()
}

#[test]
fn releases_hold_only_tracked_files() {
    let repository = Repository::new();
    let real = nexus_tools::repository_root().join(".gitignore");
    repository.write(".gitignore", &fs::read_to_string(real).unwrap());
    repository.write("HERMES/VERSION", "0.1.0\n");
    repository.write("HERMES/README.md", "standalone project");
    repository.write("HERMES/setup.sh", "#!/bin/sh\n");
    repository.write("HERMES/testdata/results/case.json", "{}");
    repository.git(&["add", "-A"]);
    // D23: files that Git does not know used to end up in the release.
    repository.write("HERMES/notes-untracked.txt", "private");
    for directory in LOCAL_STATE {
        for parent in ["", "HERMES/", "HERMES/nested/"] {
            let path = format!("{parent}{directory}/private.json");
            repository.write(&path, "{\"local\": true}");
            assert!(
                repository.git(&["check-ignore", "--quiet", &path]),
                "{path} is not ignored"
            );
        }
        // Even a forced commit must not reach the release.
        let forced = format!("HERMES/{directory}/private.json");
        repository.git(&["add", "-f", &forced]);
    }

    let asset = package::build(&repository.0, "HERMES").unwrap();
    let mut found = names(&asset);
    found.sort();
    assert_eq!(
        found,
        [
            "HERMES-v0.1.0/LICENSE",
            "HERMES-v0.1.0/README.md",
            "HERMES-v0.1.0/VERSION",
            "HERMES-v0.1.0/setup.sh",
        ]
    );
    isolation::check(&asset).unwrap();
}

#[test]
fn building_is_repeatable_and_replaces_the_previous_version() {
    let repository = Repository::new();
    for project in ["EDEN", "ETHOS"] {
        repository.write(&format!("{project}/VERSION"), "2.0.0");
        repository.write(&format!("{project}/README.md"), project);
    }
    repository.git(&["add", "-A"]);
    let eden = package::build(&repository.0, "EDEN").unwrap();
    let ethos = package::build(&repository.0, "ETHOS").unwrap();
    let bytes = fs::read(&eden).unwrap();
    package::build(&repository.0, "EDEN").unwrap();
    assert_eq!(fs::read(&eden).unwrap(), bytes);

    repository.write("EDEN/VERSION", "2.1.0");
    let current = package::build(&repository.0, "EDEN").unwrap();
    assert!(current.ends_with("EDEN/EDEN-v2.1.0.zip"));
    assert!(!eden.exists());
    assert!(ethos.exists());
    assert_eq!(
        isolation::built_archives(&repository.0).unwrap(),
        [current, ethos]
    );
}

#[test]
fn every_crate_forbids_unsafe() {
    let repository = Repository::new();
    repository.write("A/Cargo.toml", "[package]\nname = \"a\"\n");
    assert!(preflight::check_rust(&repository.0)
        .unwrap_err()
        .contains("A/Cargo.toml"));
    repository.write("A/Cargo.toml", "[lints.rust]\nunsafe_code = \"forbid\"\n");
    preflight::check_rust(&repository.0).unwrap();
}

#[test]
fn packaging_rejects_bad_input() {
    let repository = Repository::new();
    assert!(package::build(&repository.0, "UNKNOWN").is_err());
    repository.write("GAIA/VERSION", "1.0");
    assert!(package::build(&repository.0, "GAIA")
        .unwrap_err()
        .contains("SemVer"));
    repository.write("GAIA/VERSION", "1.0.0");
    assert!(package::build(&repository.0, "GAIA")
        .unwrap_err()
        .contains("no files"));
    repository.write(
        "GAIA/data.csv",
        "version https://git-lfs.github.com/spec/v1\n",
    );
    repository.git(&["add", "-A"]);
    assert!(package::build(&repository.0, "GAIA")
        .unwrap_err()
        .contains("LFS pointer"));
}

#[test]
fn historical_releases_are_selected_without_building() {
    let repository = Repository::new();
    repository.write(
        "_release_assets/historical/EDEN/EDEN-v0.1.0.zip",
        "preserved",
    );
    let path = package::historical(&repository.0, "EDEN", "0.1.0").unwrap();
    let mut content = String::new();
    File::open(path)
        .unwrap()
        .read_to_string(&mut content)
        .unwrap();
    assert_eq!(content, "preserved");
    assert!(!repository.0.join("_release_assets/built").exists());
    assert!(package::historical(&repository.0, "EDEN", "0.2.0").is_err());
    assert!(package::historical(&repository.0, "BEAM", "0.1.0").is_err());
}

#[test]
fn isolation_rejects_foreign_content() {
    let repository = Repository::new();
    let path = repository.0.join("bad.zip");
    let write = |entries: &[String]| {
        let mut archive = zip::ZipWriter::new(File::create(&path).unwrap());
        for entry in entries {
            archive
                .start_file(entry.as_str(), zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.write_all(b"{}").unwrap();
        }
        archive.finish().unwrap();
    };
    for directory in LOCAL_STATE.into_iter().chain(["integration", ".git", ".."]) {
        write(&[format!("HERMES-v0.1.0/nested/{directory}/private.json")]);
        assert!(isolation::check(&path).is_err(), "{directory}");
    }
    write(&["A/README.md".into(), "B/README.md".into()]);
    assert!(isolation::check(&path)
        .unwrap_err()
        .contains("one top-level"));
    write(&[]);
    assert!(isolation::check(&path).unwrap_err().contains("empty"));
}

#[test]
fn only_declared_submodules_may_hold_git_metadata() {
    let repository = Repository::new();
    repository.write("submodules/skills/example/.git", "gitdir: elsewhere\n");
    let skill = repository.0.join("submodules/skills/example/.git");
    assert_eq!(preflight::undeclared_git_metadata(&repository.0), [skill]);

    repository.write(
        ".gitmodules",
        "[submodule \"example\"]\n\tpath = submodules/skills/example\n\turl = https://example.com/x.git\n",
    );
    assert!(preflight::undeclared_git_metadata(&repository.0).is_empty());

    let stray = repository.0.join("HERMES/.git");
    fs::create_dir_all(&stray).unwrap();
    assert_eq!(preflight::undeclared_git_metadata(&repository.0), [stray]);
}
