//! Run records for outputs that no HERMES run produced.
//!
//! ATLAS reads `hermes.run_manifest.v1`. This module writes one for the files of
//! a single project, so ATLAS can show and verify them without HERMES.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::contracts::{self, Result};

/// Copy the output files of a project to a new run directory and describe them.
///
/// The only step of the run is this copy. The record does not claim to know how
/// or when the project made the files.
pub fn record(project: &str, run: &Path, files: &[PathBuf]) -> Result<()> {
    let version = contracts::producer(project)?["version"].clone();
    if files.is_empty() {
        return Err("record needs at least one file".into());
    }
    if run.exists() {
        return Err(format!("{} already exists", run.display()));
    }
    let run_id = run
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("{} does not name a run", run.display()))?
        .to_string();
    for (index, file) in files.iter().enumerate() {
        if !file.is_file() {
            return Err(format!("{} is not a file", file.display()));
        }
        if files[..index]
            .iter()
            .any(|known| known.file_name() == file.file_name())
        {
            return Err(format!("two files are called {:?}", file.file_name()));
        }
    }

    let started = SystemTime::now();
    let step = project.to_lowercase();
    let directory = run.join("artifacts").join(&step);
    let logs = run.join("logs");
    for path in [&directory, &logs] {
        fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    // `canonicalize` gives paths on Windows that other programs do not read.
    let run = std::env::current_dir()
        .map_err(|error| format!("current folder: {error}"))?
        .join(run);
    let (directory, logs) = (run.join("artifacts").join(&step), run.join("logs"));

    let mut artifacts = Vec::new();
    for file in files {
        let copy = directory.join(file.file_name().expect("a file has a name"));
        let fail = |error: std::io::Error| format!("{}: {error}", file.display());
        fs::copy(file, &copy).map_err(fail)?;
        let bytes = fs::read(&copy).map_err(fail)?;
        artifacts.push(json!({
            "path": copy,
            "size_bytes": bytes.len(),
            "sha256": digest(&bytes),
        }));
    }
    // A HERMES run points to its scenario. Here this file takes that place.
    let description = json!({
        "schema": "nexus.recorded_output.v1",
        "producer": {"project": project, "version": version},
        "artifacts": artifacts,
    });
    let description_path = run.join("recorded_output.json");
    let description_text = format!("{description:#}\n");
    contracts::write_text(&description_path, &description_text)?;
    let hash = digest(description_text.as_bytes());

    let (stdout, stderr) = (
        logs.join(format!("{step}.stdout.log")),
        logs.join(format!("{step}.stderr.log")),
    );
    contracts::write_text(&stdout, "")?;
    contracts::write_text(&stderr, "")?;

    let finished = SystemTime::now();
    let (start, end) = (timestamp(started), timestamp(finished));
    let telemetry = run.join("telemetry.jsonl");
    let event = |time: &str, step: Option<&str>, state: &str| {
        let mut event = json!({"timestamp": time, "run_id": run_id, "state": state});
        if let Some(step) = step {
            event["step"] = step.into();
        }
        format!("{event}\n")
    };
    contracts::write_text(
        &telemetry,
        &[
            event(&start, None, "running"),
            event(&start, Some(&step), "running"),
            event(&end, Some(&step), "succeeded"),
            event(&end, None, "succeeded"),
        ]
        .concat(),
    )?;

    let arguments: Vec<Value> = ["record", project]
        .into_iter()
        .map(Value::from)
        .chain([json!(run)])
        .chain(files.iter().map(|file| json!(file)))
        .collect();
    let duration = finished
        .duration_since(started)
        .map_or(0, |time| time.as_millis() as u64);
    let manifest = json!({
        "schema": "hermes.run_manifest.v1",
        "hermes_version": format!("none (nexus-adapters {})", env!("CARGO_PKG_VERSION")),
        "run_id": run_id,
        "run_fingerprint": hash,
        "status": "succeeded",
        "scenario": {
            "name": format!("{project} output"),
            "path": description_path,
            "sha256": hash,
            "seed": 0,
        },
        "working_directory": run,
        "runtime": {
            "go_version": "none",
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
        },
        "started_at": start,
        "finished_at": end,
        "telemetry_path": telemetry,
        "steps": [{
            "name": step,
            "status": "succeeded",
            "command": "nexus-adapters",
            "args": arguments,
            "started_at": start,
            "finished_at": end,
            "duration_ms": duration,
            "exit_code": 0,
            "stdout_log": stdout,
            "stderr_log": stderr,
            "artifacts": artifacts,
        }],
    });
    contracts::write_text(&run.join("manifest.json"), &format!("{manifest:#}\n"))
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// RFC 3339 time in UTC with milliseconds.
fn timestamp(time: SystemTime) -> String {
    let elapsed = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let seconds = elapsed.as_secs();
    // Gregorian date of a day count, for years that start in March.
    let days = seconds / 86_400 + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let shifted = (5 * day + 2) / 153;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    format!(
        "{:04}-{month:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        era * 400 + year + u64::from(month <= 2),
        day - (153 * shifted + 2) / 5 + 1,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60,
        elapsed.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn timestamps_match_known_dates() {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00.000Z"),
            (951_827_696, "2000-02-29T12:34:56.000Z"),
            (1_798_761_599, "2026-12-31T23:59:59.000Z"),
            (4_107_542_400, "2100-03-01T00:00:00.000Z"),
        ] {
            assert_eq!(timestamp(UNIX_EPOCH + Duration::from_secs(seconds)), text);
        }
    }
}
