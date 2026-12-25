use aegis::io::config::{parse_json_config, parse_toml_config};
use aegis::io::json::{parse, JsonValue};
use aegis::io::report::AnalysisReport;
use aegis::models::Architecture;

#[test]
fn json_decodes_surrogate_pairs() {
    assert_eq!(
        parse(r#""\uD83D\uDE80""#).unwrap(),
        JsonValue::String("🚀".into())
    );
    for text in [r#""\uD83D""#, r#""\uDE80""#, r#""\uD83D\u0041""#] {
        assert!(parse(text).is_err());
    }
}

#[test]
fn json_rejects_malformed_numbers_and_whitespace() {
    for text in ["01", "-01", "-.5", "00.5", "\u{000b}1", "1\u{000c}"] {
        assert!(parse(text).is_err(), "accepted {text:?}");
    }
    for text in ["0", "-0", "0.5", "1e+2", " \t\r\n1 "] {
        assert!(parse(text).is_ok(), "rejected {text:?}");
    }
}

const TOML: &str = r#"
name = "demo"
mission_hours = 1000.0
architecture = "k_out_of_n"
minimum_operational = 1
monte_carlo_runs = 2000
seed = 5

[[components]]
id = "a"
distribution = "exponential"
failure_rate_per_hour = 1e-5
repair_rate_per_hour = 1e-2

[[components]]
id = "b"
distribution = "weibull"
shape = 1.2
scale_hours = 90000.0
"#;

const JSON: &str = r#"{
  "name": "demo",
  "mission_hours": 1000.0,
  "architecture": "parallel",
  "monte_carlo_runs": 2000,
  "seed": 5,
  "components": [
    {"id":"a", "distribution":"exponential", "failure_rate_per_hour":1e-5}
  ]
}"#;

#[test]
fn toml_parser_builds_valid_config() {
    let config = parse_toml_config(TOML).unwrap();
    assert_eq!(config.system.components.len(), 2);
    assert_eq!(
        config.system.architecture,
        Architecture::KOutOfN {
            minimum_operational: 1
        }
    );
    assert_eq!(config.seed, 5);
}

#[test]
fn json_parser_builds_valid_config() {
    let config = parse_json_config(JSON).unwrap();
    assert_eq!(config.system.components.len(), 1);
    assert_eq!(config.system.architecture, Architecture::Parallel);
}

#[test]
fn report_is_machine_readable_json_shape() {
    let config = parse_toml_config(TOML).unwrap();
    let report = AnalysisReport::from_config(&config)
        .unwrap()
        .to_json_pretty();
    assert!(report.contains("\"schema\": \"aegis.analysis.v1\""));
    assert!(report.contains("\"system_reliability\""));
    assert!(report.contains("\"components\""));
}

#[test]
fn misspelled_and_repeated_keys_are_rejected() {
    let cases = [
        (TOML.replace("seed = 5", "sede = 5"), "unknown key 'sede'"),
        (
            TOML.replace("seed = 5", "seed = 5\nseed = 6"),
            "duplicate TOML key 'seed'",
        ),
        (
            TOML.replace("shape = 1.2", "shape = 1.2\nfailure_rate_per_hour = 1e-5"),
            "component 1",
        ),
        (
            TOML.replace("k_out_of_n", "series"),
            "minimum_operational only applies",
        ),
        (
            TOML.replace("\"demo\"", "\"demo\" extra"),
            "valid quoted string",
        ),
    ];
    for (text, message) in cases {
        let error = parse_toml_config(&text).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
    }
    let cases = [
        (JSON.replace("\"seed\"", "\"sede\""), "unknown key 'sede'"),
        (
            JSON.replace("\"seed\": 5", "\"seed\": 5, \"seed\": 6"),
            "duplicate JSON field 'seed'",
        ),
        (
            JSON.replace("\"seed\": 5", "\"seed\": -5"),
            "must be an integer",
        ),
        (
            JSON.replace("\"id\":\"a\"", "\"id\":\"a\", \"rate\": 1"),
            "unknown key 'rate'",
        ),
    ];
    for (text, message) in cases {
        let error = parse_json_config(&text).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn seeds_keep_all_their_bits() {
    let config =
        parse_json_config(&JSON.replace("\"seed\": 5", "\"seed\": 9007199254740993")).unwrap();
    assert_eq!(config.seed, 9_007_199_254_740_993);
    let config =
        parse_toml_config(&TOML.replace("seed = 5", "seed = 18446744073709551615")).unwrap();
    assert_eq!(config.seed, u64::MAX);
}

#[test]
fn toml_strings_are_unescaped_once() {
    let config = parse_toml_config(&TOML.replace("\"demo\"", r#""a\\n \"b\" \u00e9""#)).unwrap();
    assert_eq!(config.system.name, "a\\n \"b\" é");
}

#[test]
fn deep_json_is_an_error_instead_of_a_crash() {
    assert!(parse(&"[".repeat(1_000_000)).is_err());
}

#[test]
fn reports_keep_small_numbers() {
    let text = TOML
        .replace("minimum_operational = 1", "minimum_operational = 2")
        .replace("scale_hours = 90000.0", "scale_hours = 50.0");
    let config = parse_toml_config(&text).unwrap();
    let report = AnalysisReport::from_config(&config).unwrap();
    let JsonValue::Object(fields) = parse(&report.to_json_pretty()).unwrap() else {
        panic!()
    };
    assert!(report.system_reliability > 0.0 && report.system_reliability < 1e-10);
    assert_eq!(
        fields["system_reliability"],
        JsonValue::Number(report.system_reliability)
    );
}
