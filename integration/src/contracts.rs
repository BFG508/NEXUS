//! Loading, validating and writing versioned NEXUS contracts.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::schema;

pub type Result<T> = std::result::Result<T, String>;

macro_rules! contracts {
    ($($name:literal),+ $(,)?) => {
        /// Every contract name with the text of its schema.
        pub const SCHEMAS: &[(&str, &str)] = &[$((
            concat!("nexus.", $name, ".v1"),
            include_str!(concat!("../contracts/", $name, ".v1.schema.json")),
        )),+];
    };
}

contracts!(
    "communication_state",
    "eden_initialization",
    "habitability",
    "semantic_culture_profile",
    "society_state",
    "stellar_system",
    "stochastic_event",
    "tactical_state",
    "trajectory_request",
);

/// Directory that holds the sibling projects.
pub fn nexus_root() -> PathBuf {
    // Cargo sets the variable again when it runs the program. That value is right
    // even if several checkouts share one build directory.
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
        .parent()
        .expect("integration/ has a parent directory")
        .to_path_buf()
}

/// Producer record with the version that the project declares now.
pub fn producer(project: &str) -> Result<Value> {
    let path = nexus_root().join(project).join("VERSION");
    let version = read_text(&path)?;
    Ok(json!({"project": project, "version": version.trim()}))
}

/// Producer record for outputs that the integration layer creates itself.
pub fn integration_producer() -> Value {
    json!({"project": "NEXUS integration", "version": env!("CARGO_PKG_VERSION")})
}

pub fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_str(&read_text(path)?).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn write_text(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

/// Check a contract against its schema and the rules that a schema cannot state.
pub fn validate(value: &Value) -> Result<()> {
    let name = value["schema"].as_str().unwrap_or_default();
    let (_, text) = SCHEMAS
        .iter()
        .find(|(known, _)| *known == name)
        .ok_or_else(|| format!("unsupported NEXUS schema {}", value["schema"]))?;
    let rules: Value = serde_json::from_str(text).map_err(|error| format!("{name}: {error}"))?;
    let mut found = schema::violations(&rules, value);
    if found.is_empty() {
        found = semantic_violations(name, &value["payload"]);
    }
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!("{name}: {}", found.join("; ")))
    }
}

/// Validate a contract and require one specific schema.
pub fn expect(value: &Value, name: &str) -> Result<()> {
    if value["schema"] != name {
        return Err(format!("expected {name}, got {}", value["schema"]));
    }
    validate(value)
}

pub fn load(path: &Path, name: &str) -> Result<Value> {
    let value = read_json(path)?;
    expect(&value, name).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(value)
}

pub fn write(path: &Path, value: &Value) -> Result<()> {
    validate(value)?;
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    write_text(path, &(text + "\n"))
}

fn semantic_violations(name: &str, payload: &Value) -> Vec<String> {
    let mut found = Vec::new();
    for (contract, list, id) in [
        ("nexus.tactical_state.v1", "assets", "id"),
        ("nexus.stellar_system.v1", "planets", "id"),
        ("nexus.communication_state.v1", "links", "asset_id"),
        ("nexus.semantic_culture_profile.v1", "concepts", "id"),
        ("nexus.habitability.v1", "targets", "planet_id"),
    ] {
        if contract != name {
            continue;
        }
        let mut seen = HashSet::new();
        for item in payload[list].as_array().into_iter().flatten() {
            if !seen.insert(item[id].as_str()) {
                found.push(format!("$.payload.{list}: duplicate {id} {}", item[id]));
            }
        }
    }
    for (contract, field) in [
        ("nexus.eden_initialization.v1", "initial_doctrine_fractions"),
        ("nexus.society_state.v1", "doctrine_fractions"),
    ] {
        let total: f64 = payload[field]
            .as_object()
            .into_iter()
            .flat_map(|all| all.values())
            .filter_map(Value::as_f64)
            .sum();
        // An extinct population has no doctrine mass to distribute.
        let extinct = payload["population_size"] == 0 && total == 0.0;
        if contract == name && !extinct && (total - 1.0).abs() > 1e-9 {
            found.push(format!(
                "$.payload.{field}: the fractions add up to {total}, not 1"
            ));
        }
    }
    found
}
