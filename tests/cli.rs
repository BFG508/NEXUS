use aegis::io::json::{parse, JsonValue};
use std::process::{Command, Output};

fn aegis(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aegis"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(arguments)
        .output()
        .unwrap()
}

fn report(arguments: &[&str]) -> Vec<(String, JsonValue)> {
    let output = aegis(arguments);
    assert!(output.status.success(), "{output:?}");
    match parse(&String::from_utf8(output.stdout).unwrap()).unwrap() {
        JsonValue::Object(fields) => fields.into_iter().collect(),
        other => panic!("not an object: {other:?}"),
    }
}

fn names(fields: &[(String, JsonValue)]) -> Vec<&str> {
    let mut names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_unstable();
    names
}

fn field<'a>(fields: &'a [(String, JsonValue)], name: &str) -> &'a JsonValue {
    &fields.iter().find(|(key, _)| key == name).unwrap().1
}

#[test]
fn version_command_matches_package_version() {
    let output = aegis(&["version"]);
    assert!(output.status.success());
    let expected = include_str!("../VERSION").trim();
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
}

#[test]
fn exit_codes_separate_usage_from_failed_studies() {
    for (arguments, code) in [
        (vec!["help"], 0),
        (vec!["validate", "examples/example.toml"], 0),
        (vec!["validate", "config/missing.toml"], 1),
        (vec!["analyze", "Cargo.toml"], 1),
        (
            vec!["monte-carlo", "examples/example.toml", "--runs", "0"],
            1,
        ),
        (vec!["launch"], 2),
        (vec!["validate"], 2),
        (vec!["analyze"], 2),
        (vec!["analyze", "examples/example.toml", "--verbose"], 2),
        (vec!["monte-carlo", "examples/example.toml", "--runs"], 2),
        (
            vec!["monte-carlo", "examples/example.toml", "--seed", "-1"],
            2,
        ),
    ] {
        let output = aegis(&arguments);
        assert_eq!(output.status.code(), Some(code), "{arguments:?}");
        // A failure never leaves half a report on standard output.
        assert!(code == 0 || output.stdout.is_empty(), "{arguments:?}");
    }
}

// docs/CONTRACTS.md lists these fields. 1.x may add fields, never remove them.
#[test]
fn analysis_report_has_the_documented_fields() {
    let fields = report(&["analyze", "examples/example.json"]);
    assert_eq!(
        names(&fields),
        [
            "aegis_version",
            "architecture",
            "components",
            "mission_hours",
            "schema",
            "system_name",
            "system_reliability",
            "system_steady_state_availability",
        ]
    );
    assert_eq!(
        field(&fields, "schema"),
        &JsonValue::String("aegis.analysis.v1".to_string())
    );
    // One component has no repair model, so the system has no steady state.
    assert_eq!(
        field(&fields, "system_steady_state_availability"),
        &JsonValue::Null
    );
}

#[test]
fn monte_carlo_report_has_the_documented_fields_and_repeats() {
    let arguments = [
        "monte-carlo",
        "examples/example.json",
        "--runs",
        "5000",
        "--seed",
        "9",
    ];
    let fields = report(&arguments);
    assert_eq!(
        names(&fields),
        [
            "aegis_version",
            "analytic_reliability",
            "architecture",
            "ci95_lower",
            "ci95_upper",
            "mission_hours",
            "runs",
            "schema",
            "seed",
            "standard_error",
            "survival_probability",
            "survived",
            "system_name",
        ]
    );
    assert_eq!(fields, report(&arguments));
}

#[test]
fn output_option_writes_the_same_report() {
    let path = std::env::temp_dir().join(format!("aegis-cli-{}.json", std::process::id()));
    let direct = aegis(&["analyze", "examples/example.toml"]).stdout;
    let output = aegis(&[
        "analyze",
        "examples/example.toml",
        "--output",
        path.to_str().unwrap(),
    ]);
    assert!(output.status.success());
    let written = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(written, direct);
}
