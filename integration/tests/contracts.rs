use std::path::{Path, PathBuf};

use nexus_integration::contracts::{read_json, validate, SCHEMAS};
use nexus_integration::schema::violations;
use serde_json::{json, Value};

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

#[test]
fn every_schema_file_is_registered_under_its_title() {
    let mut files = 0;
    for entry in std::fs::read_dir(base().join("contracts")).unwrap() {
        let path = entry.unwrap().path();
        let schema = read_json(&path).unwrap();
        let title = schema["title"].as_str().unwrap();
        assert_eq!(schema["properties"]["schema"]["const"], title);
        assert!(
            SCHEMAS.iter().any(|(name, _)| *name == title),
            "{title} is not registered"
        );
        files += 1;
    }
    assert_eq!(files, SCHEMAS.len());
}

#[test]
fn fixtures_are_valid_contracts() {
    for entry in std::fs::read_dir(base().join("fixtures")).unwrap() {
        let path = entry.unwrap().path();
        validate(&read_json(&path).unwrap()).unwrap();
    }
}

#[test]
fn incomplete_contracts_are_rejected() {
    assert!(
        validate(&json!({"schema": "nexus.tactical_state.v1", "producer": {}, "payload": {}}))
            .is_err()
    );
    assert!(validate(&json!({"schema": "nexus.unknown.v1"})).is_err());
    assert!(validate(&json!([])).is_err());
}

// D22: only the top-level keys were checked before.
#[test]
fn nested_values_are_checked() {
    let fixture = |name: &str| read_json(&base().join("fixtures").join(name)).unwrap();
    let cases: [(&str, &str, Value, &str); 8] = [
        (
            "tactical_state.json",
            "/payload/assets/0/integrity",
            json!(999),
            "at most 100",
        ),
        (
            "tactical_state.json",
            "/payload/assets/0/integrity",
            json!("90"),
            "expected \"integer\"",
        ),
        (
            "tactical_state.json",
            "/payload/assets/0/delta_v",
            json!(-1),
            "at least 0",
        ),
        (
            "tactical_state.json",
            "/payload/assets/1/id",
            json!("A-001"),
            "duplicate id",
        ),
        (
            "stellar_system.json",
            "/payload/planets/0/eccentricity",
            json!(1.0),
            "less than 1",
        ),
        (
            "stellar_system.json",
            "/payload/star",
            json!({}),
            "missing field",
        ),
        (
            "stochastic_event.json",
            "/payload/modifiers/integrity_delta",
            json!(1.5),
            "integer",
        ),
        (
            "semantic_profile.json",
            "/payload/concepts/0/bootstrap_sufficient",
            json!("true"),
            "boolean",
        ),
    ];
    for (file, pointer, value, message) in cases {
        let mut contract = fixture(file);
        *contract.pointer_mut(pointer).unwrap() = value;
        let error = validate(&contract).unwrap_err();
        assert!(error.contains(message), "{pointer}: {error}");
    }
}

#[test]
fn unsupported_schema_keywords_are_reported() {
    let found = violations(&json!({"type": "string", "pattern": "^a"}), &json!("b"));
    assert_eq!(found, ["$: unsupported schema keyword \"pattern\""]);
}
