use std::fs;
use std::path::{Path, PathBuf};

use nexus_integration::adapters::*;
use nexus_integration::contracts::{nexus_root, read_json, validate};
use serde_json::{json, Value};

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn fixture(name: &str) -> Value {
    read_json(&base().join("fixtures").join(name)).unwrap()
}

fn policy(name: &str) -> Value {
    read_json(&base().join("policies").join(name)).unwrap()
}

fn version(project: &str) -> String {
    fs::read_to_string(nexus_root().join(project).join("VERSION"))
        .unwrap()
        .trim()
        .to_string()
}

fn scratch(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("nexus-adapters-{}-{name}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn communication(gain: f64, status: &str) -> Value {
    let link = |id: &str| json!({"asset_id": id, "normalized_array_gain": gain, "status": status});
    json!({
        "schema": "nexus.communication_state.v1",
        "producer": {"project": "BEAM", "version": "0.1.1"},
        "payload": {"links": [link("A-001"), link("A-002")]},
    })
}

#[test]
fn scale_event_changes_only_its_targets() {
    let updated = apply_scale_event(
        &fixture("tactical_state.json"),
        &fixture("stochastic_event.json"),
    )
    .unwrap();
    validate(&updated).unwrap();
    let assets = &updated["payload"]["assets"];
    assert_eq!(
        (&assets[0]["integrity"], &assets[0]["delta_v"]),
        (&json!(75), &json!(480))
    );
    assert_eq!(
        (&assets[1]["integrity"], &assets[1]["delta_v"]),
        (&json!(100), &json!(800))
    );
    assert_eq!(updated["producer"]["source_event"], "fixture-event-001");
}

#[test]
fn scale_event_targets_are_explicit_and_bounded() {
    let tactical = fixture("tactical_state.json");
    let mut event = fixture("stochastic_event.json");
    let modifiers = event.pointer_mut("/payload/modifiers").unwrap();
    *modifiers = json!({"asset_ids": [], "integrity_delta": -15});
    let untouched = apply_scale_event(&tactical, &event).unwrap();
    assert_eq!(untouched["payload"], tactical["payload"]);

    event["payload"]["modifiers"] = json!({"integrity_delta": -500, "delta_v_delta": 200000});
    let all = apply_scale_event(&tactical, &event).unwrap();
    for asset in all["payload"]["assets"].as_array().unwrap() {
        assert_eq!(
            (&asset["integrity"], &asset["delta_v"]),
            (&json!(0), &json!(99999))
        );
    }

    event["payload"]["modifiers"] = json!({"asset_ids": ["A-404"]});
    assert!(apply_scale_event(&tactical, &event)
        .unwrap_err()
        .contains("A-404"));
}

#[test]
fn beam_computes_the_gains() {
    let state = beam_from_tactical(&fixture("tactical_state.json"), 1.0e9, "python3").unwrap();
    validate(&state).unwrap();
    assert_eq!(state["producer"]["version"], version("BEAM"));
    let gain = |index: usize| {
        state["payload"]["links"][index]["normalized_array_gain"]
            .as_f64()
            .unwrap()
    };
    assert!((gain(0) - 1.0).abs() < 1e-12);
    // Closed form for ten elements at half-wavelength spacing, steered to 75 and read at 78 degrees.
    let psi = std::f64::consts::PI * (78f64.to_radians().cos() - 75f64.to_radians().cos());
    let expected = ((5.0 * psi).sin() / (10.0 * (psi / 2.0).sin())).abs();
    assert!((gain(1) - expected).abs() < 1e-9);
}

#[test]
fn beam_errors_reach_the_caller() {
    let error = beam_from_tactical(&fixture("tactical_state.json"), -1.0, "python3").unwrap_err();
    assert!(error.contains("frequency_hz"), "{error}");
}

// D21: a snapshot without pointing used to give every link a gain of one.
#[test]
fn snapshot_needs_a_pointing_policy_for_beam() {
    let text = format!("{:<10}{:<10}{:03}{:05}\n", "RELAY", "A-002", 90, 500);
    let plain = spartan_snapshot(&text, None).unwrap();
    assert_eq!(
        plain["payload"]["assets"],
        json!([{"type": "RELAY", "id": "A-002", "integrity": 90, "delta_v": 500}])
    );
    assert_eq!(plain["producer"]["version"], version("SPARTAN"));
    assert!(beam_from_tactical(&plain, 1.0e9, "python3")
        .unwrap_err()
        .contains("beam_target_deg"));

    let pointed = spartan_snapshot(&text, Some(&policy("spartan_pointing.example.json"))).unwrap();
    let state = beam_from_tactical(&pointed, 1.0e9, "python3").unwrap();
    assert!(
        state["payload"]["links"][0]["normalized_array_gain"]
            .as_f64()
            .unwrap()
            < 1.0
    );
}

#[test]
fn damaged_snapshot_records_are_errors() {
    for text in [
        "SCOUT A-001",
        "SCOUT     A-001     0x000500",
        "SCOUT     A-001     99900500",
    ] {
        assert!(spartan_snapshot(text, None).is_err(), "{text}");
    }
}

#[test]
fn levi_request_separates_requirement_and_observation() {
    let stellar = fixture("stellar_system.json");
    let request = build_levi_request(&stellar, &communication(0.5, "DEGRADED"), 0, 1, 0.8).unwrap();
    validate(&request).unwrap();
    assert_eq!(request["payload"]["origin"]["id"], "fixture-b");
    assert_eq!(request["payload"]["target"]["id"], "fixture-c");
    let constraints = &request["payload"]["constraints"];
    assert_eq!(constraints["minimum_communication_gain"], 0.8);
    assert_eq!(constraints["observed_communication_gain"], 0.5);
    assert_eq!(constraints["communication_requirement_met"], false);

    let mut silent = communication(1.0, "NOMINAL");
    silent["payload"]["links"] = json!([]);
    assert!(build_levi_request(&stellar, &silent, 0, 1, 0.8).is_err());
    assert!(build_levi_request(&stellar, &communication(1.0, "NOMINAL"), 0, 7, 0.8).is_err());
}

#[test]
fn aegis_case_follows_the_policy() {
    let tactical = fixture("tactical_state.json");
    let policy = policy("aegis_from_nexus.example.json");
    let case = build_aegis_case(&tactical, &communication(0.5, "DEGRADED"), &policy).unwrap();
    assert!(case.contains("name = \"aegis-nexus-demo-v1\""));
    let rates: Vec<f64> = case
        .lines()
        .filter_map(|line| line.strip_prefix("failure_rate_per_hour = "))
        .map(|rate| rate.parse().unwrap())
        .collect();
    // 2e-5 * (1 + 10 * 0.01) * 1.5 and 1.5e-5 * 1 * 1.5, both per hour.
    assert_eq!(rates.len(), 2);
    assert!((rates[0] - 3.3e-5).abs() < 1e-18 && (rates[1] - 2.25e-5).abs() < 1e-18);

    let mut partial = communication(1.0, "NOMINAL");
    partial["payload"]["links"].as_array_mut().unwrap().pop();
    assert!(build_aegis_case(&tactical, &partial, &policy)
        .unwrap_err()
        .contains("A-002"));
}

#[test]
fn ethos_mapping_is_normalized_and_recorded() {
    let policy = policy("ethos_to_eden.example.json");
    let result = ethos_to_eden(&fixture("semantic_profile.json"), &policy, 240).unwrap();
    validate(&result).unwrap();
    assert_eq!(result["payload"]["population_size"], 240);
    assert_eq!(
        result["payload"]["mapping_policy"]["policy_id"],
        policy["policy_id"]
    );

    let mut wrong = policy.clone();
    wrong["concept_weights"]["soul"] = json!({"Stoic": 0.1});
    assert!(
        ethos_to_eden(&fixture("semantic_profile.json"), &wrong, 240)
            .unwrap_err()
            .contains("Stoic")
    );
}

// D20: the genome centers used to disappear on the way to EDEN.
#[test]
fn eden_config_keeps_the_genome_centers() {
    let mut policy = policy("ethos_to_eden.example.json");
    policy["genome_centers"]["Altruist"] = json!({
        "base_cooperation": 0.8, "reciprocity": 0.3, "other_regard": 0.6, "forgiveness": 0.4
    });
    let initialization = ethos_to_eden(&fixture("semantic_profile.json"), &policy, 120).unwrap();
    let config = eden_initialization_to_config(&initialization, 25, 9).unwrap();
    for expected in [
        "population_size = 120\ngenerations = 25\nseed = 9\n",
        "[initial_doctrine_fractions]",
        "[genome_centers.Altruist]\nbase_cooperation = 0.8\nreciprocity = 0.3\nother_regard = 0.6\nforgiveness = 0.4\n",
        "[genome_centers.StrictReciprocal]",
    ] {
        assert!(config.contains(expected), "missing {expected:?} in:\n{config}");
    }
}

#[test]
fn stellar_system_becomes_a_gaia_table() {
    let table = stellar_to_gaia_csv(&fixture("stellar_system.json")).unwrap();
    let mut reader = csv::Reader::from_reader(table.as_bytes());
    let rows: Vec<std::collections::HashMap<String, String>> =
        reader.deserialize().map(Result::unwrap).collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["pl_name"], "fixture-b");
    assert_eq!(rows[0]["st_mass"], "1.0");
    assert_eq!(rows[0]["discoverymethod"], "ASTRA simulation");
}

#[test]
fn eden_metrics_export_the_last_generation() {
    let path = scratch("eden").join("metrics.csv");
    let header =
        "generation,population_size,egoist_fraction,altruist_fraction,utilitarian_fraction,\
                  reciprocal_fraction,cooperation_rate,mean_energy,strategy_diversity\n";
    fs::write(
        &path,
        format!(
            "{header}0,100,0.25,0.25,0.25,0.25,0.5,100.0,1.0\n1,90,0.1,0.2,0.3,0.4,0.6,80.5,0.9\n"
        ),
    )
    .unwrap();
    let state = eden_export_state(&path).unwrap();
    validate(&state).unwrap();
    assert_eq!(state["payload"]["population_size"], 90);
    assert_eq!(
        state["payload"]["doctrine_fractions"]["StrictReciprocal"],
        0.4
    );
    fs::write(&path, header).unwrap();
    assert!(eden_export_state(&path).is_err());
}

#[test]
fn ethos_language_and_version_come_from_the_results() {
    let results = scratch("ethos");
    let tables = results.join("tables");
    fs::create_dir_all(&tables).unwrap();
    let put = |name: &str, text: &str| fs::write(tables.join(name), text).unwrap();
    fs::write(
        results.join("run_metadata.toml"),
        "ethos_version = \"1.0.5\"\n",
    )
    .unwrap();
    put(
        "document_metadata.csv",
        "id,group,language\na,old,es\nb,new,es\nc,other,en\n",
    );
    put(
        "concept_frequency.csv",
        "group,concept,frequency\nold,duty,1.5\nnew,duty,2.5\n",
    );
    put(
        "contextual_valence.csv",
        "group,concept,valence\nold,duty,NaN\nnew,duty,0.25\n",
    );
    put(
        "semantic_shift.csv",
        "from_group,to_group,concept,label,shift,ci_lower,ci_upper,bootstrap_sufficient,valid_bootstraps,anchors,anchor_rank\n\
         old,new,duty,\"Duty, moral\",0.2,0.1,0.3,true,40,12,6\n",
    );
    let profile = ethos_export_profile(&results, "old", "new").unwrap();
    validate(&profile).unwrap();
    assert_eq!(profile["payload"]["analysis_language"], "es");
    assert_eq!(profile["producer"]["version"], "1.0.5");
    let concept = &profile["payload"]["concepts"][0];
    assert_eq!(concept["label"], "Duty, moral");
    assert_eq!(concept["valence_reference"], Value::Null);
    assert!(ethos_export_profile(&results, "old", "other").is_err());
}
