//! Exercise the real HERMES and ATLAS executables together.

use crate::{read_text, Result};
use serde_json::{json, Value};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(30);
const UNDEFINED: &str = "NEXUS_TEST_UNDEFINED_PREPARATION_VARIABLE";

/// A directory that disappears at the end of the check.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self> {
        let path = std::env::temp_dir().join(format!("nexus-hermes-atlas-{}", std::process::id()));
        fs::create_dir(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Session<'a> {
    hermes: &'a Path,
    atlas: &'a Path,
    work: &'a Path,
}

impl Session<'_> {
    /// Run a program and return its output. Any other exit code is an error.
    fn run(&self, program: &Path, arguments: &[&str], expected: i32) -> Result<String> {
        let shown = format!("{} {}", program.display(), arguments.join(" "));
        let log = self.work.join("output.log");
        let output = File::create(&log).map_err(|error| error.to_string())?;
        let errors = output.try_clone().map_err(|error| error.to_string())?;
        let mut child = Command::new(program)
            .args(arguments)
            .env_remove(UNDEFINED)
            .stdin(Stdio::null())
            .stdout(output)
            .stderr(errors)
            .spawn()
            .map_err(|error| format!("{shown}: {error}"))?;
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
                break status;
            }
            if start.elapsed() > TIMEOUT {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{shown}: no answer in {} s", TIMEOUT.as_secs()));
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let text = read_text(&log)?;
        if status.code() != Some(expected) {
            return Err(format!(
                "{shown}: expected exit {expected}, got {status}\n{text}"
            ));
        }
        Ok(text)
    }

    fn execute(&self, id: &str, scenario: &Path, expected: i32) -> Result<PathBuf> {
        let runs = self.work.join("runs");
        let arguments = [
            "run",
            "--runs-dir",
            text(&runs)?,
            "--run-id",
            id,
            text(scenario)?,
        ];
        self.run(self.hermes, &arguments, expected)?;
        Ok(runs.join(id))
    }

    fn inspect(&self, run: &Path) -> Result<()> {
        for command in ["validate", "inspect", "timeline"] {
            self.run(self.atlas, &[command, text(run)?], 0)?;
        }
        Ok(())
    }
}

fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| format!("{} is not UTF-8", path.display()))
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    fs::write(path, value.to_string()).map_err(|error| format!("{}: {error}", path.display()))
}

/// A failed preparation: no process, so no exit code, and a blocked dependent.
fn check_failed_lifecycle(manifest: &Value) -> Result<()> {
    let (first, second) = (&manifest["steps"][0], &manifest["steps"][1]);
    let valid = manifest["status"] == "failed"
        && first["status"] == "failed"
        && second["status"] == "blocked"
        && first.get("exit_code").is_none()
        && first["started_at"].is_string()
        && first["finished_at"].is_string();
    if valid {
        Ok(())
    } else {
        Err(format!("invalid preparation-failure lifecycle: {manifest}"))
    }
}

/// Run the whole check and describe each part that passed.
pub fn check(root: &Path, hermes: &Path, atlas: &Path) -> Result<Vec<&'static str>> {
    let absolute = |path: &Path| {
        path.canonicalize()
            .map_err(|error| format!("{}: {error}", path.display()))
    };
    let (hermes, atlas) = (absolute(hermes)?, absolute(atlas)?);
    let scratch = Scratch::new()?;
    let session = Session {
        hermes: &hermes,
        atlas: &atlas,
        work: &scratch.0,
    };

    let run = session.execute("success", &root.join("HERMES/scenarios/minimal.yaml"), 0)?;
    session.inspect(&run)?;
    session.run(&atlas, &["artifacts", "--verify", text(&run)?], 0)?;

    let scenario = scratch.0.join("failure.json");
    write_json(
        &scenario,
        &json!({
            "version": 1,
            "name": "preparation-failure",
            "steps": {
                "first": {"command": format!("${{{UNDEFINED}}}")},
                "second": {"command": "unused", "depends_on": ["first"]},
            },
        }),
    )?;
    let run = session.execute("failure", &scenario, 1)?;
    let mut manifest: Value = serde_json::from_str(&read_text(&run.join("manifest.json"))?)
        .map_err(|error| error.to_string())?;
    check_failed_lifecycle(&manifest)?;
    session.inspect(&run)?;

    let repeated = manifest["steps"][0].clone();
    manifest["steps"]
        .as_array_mut()
        .ok_or("the manifest has no steps")?
        .push(repeated);
    let duplicate = scratch.0.join("duplicate.json");
    write_json(&duplicate, &manifest)?;
    let output = session.run(&atlas, &["validate", text(&duplicate)?], 1)?;
    if !output.contains("duplicate step name") {
        return Err(format!("missing duplicate-name diagnostic:\n{output}"));
    }
    Ok(vec![
        "successful run: validation, inspection, timeline and artifact hashes",
        "failed preparation: ATLAS accepts the manifest of HERMES",
        "duplicate step names: validation error without a crash",
    ])
}
