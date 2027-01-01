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

/// What `scale roll --seed 7 integrity_delta=0-4d6 delta_v_delta=0-2d10` writes.
fn rolls() -> Value {
    json!({
        "schema": "scale.rolls.v1", "scale_version": "1.0.0", "seed": "7", "fusion": false,
        "rolls": [
            {"name": "integrity_delta", "expression": "0-4d6", "total": -17},
            {"name": "delta_v_delta", "expression": "0-2d10", "total": -6},
        ],
    })
}

#[test]
fn rolls_become_an_event_through_a_policy() {
    let policy = policy("scale_event.example.json");
    let event = scale_rolls_to_event(&rolls(), &policy, None).unwrap();
    validate(&event).unwrap();
    assert_eq!(event["producer"]["version"], "1.0.0");
    assert_eq!(
        event["payload"]["event_id"],
        "nexus.scale_event.example.v1.seed-7"
    );
    assert!((event["payload"]["severity"].as_f64().unwrap() - 0.68).abs() < 1e-12);
    let updated = apply_scale_event(&fixture("tactical_state.json"), &event).unwrap();
    assert_eq!(updated["payload"]["assets"][0]["integrity"], 73);
    assert_eq!(updated["payload"]["assets"][0]["delta_v"], 494);

    let mut unseeded = rolls();
    unseeded["seed"] = Value::Null;
    assert!(scale_rolls_to_event(&unseeded, &policy, None).is_err());
    let named = scale_rolls_to_event(&unseeded, &policy, Some("night-1")).unwrap();
    assert_eq!(named["payload"]["event_id"], "night-1");
}

#[test]
fn rolls_and_policy_must_match() {
    let good = policy("scale_event.example.json");
    let mut missing = rolls();
    missing["rolls"].as_array_mut().unwrap().pop();
    let error = scale_rolls_to_event(&missing, &good, None).unwrap_err();
    assert!(error.contains("delta_v_delta"), "{error}");
    let mut unknown = good.clone();
    unknown["modifier_rolls"] = json!({"morale": "integrity_delta"});
    assert!(scale_rolls_to_event(&rolls(), &unknown, None).is_err());
    let mut later = rolls();
    later["schema"] = "scale.rolls.v2".into();
    assert!(scale_rolls_to_event(&later, &good, None).is_err());
}

#[test]
fn import_queue_and_snapshot_are_inverse() {
    let tactical = fixture("tactical_state.json");
    let queue = tactical_to_spartan_import(&tactical).unwrap();
    assert!(queue.lines().all(|line| line.len() == 28));
    let back = spartan_snapshot(&queue, None).unwrap();
    for (left, right) in [0, 1].map(|i| {
        (
            &back["payload"]["assets"][i],
            &tactical["payload"]["assets"][i],
        )
    }) {
        for field in ["type", "id", "integrity", "delta_v"] {
            assert_eq!(left[field], right[field]);
        }
    }
    for (field, value) in [
        ("id", json!("A-0010000000")),
        ("type", json!("SEÑAL")),
        ("delta_v", json!(100000)),
    ] {
        let mut wrong = tactical.clone();
        wrong["payload"]["assets"][0][field] = value;
        assert!(tactical_to_spartan_import(&wrong).is_err(), "{field}");
    }
}

#[test]
fn beam_computes_the_gains() {
    let state = beam_from_tactical(&fixture("tactical_state.json"), 1.0e9, PYTHON).unwrap();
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
    let error = beam_from_tactical(&fixture("tactical_state.json"), -1.0, PYTHON).unwrap_err();
    assert!(error.contains("the frequency"), "{error}");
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
    assert!(beam_from_tactical(&plain, 1.0e9, PYTHON)
        .unwrap_err()
        .contains("beam_target_deg"));

    let pointed = spartan_snapshot(&text, Some(&policy("spartan_pointing.example.json"))).unwrap();
    let state = beam_from_tactical(&pointed, 1.0e9, PYTHON).unwrap();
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
    let request =
        build_levi_request(&stellar, Some(&communication(0.5, "DEGRADED")), 0, 1, 0.8).unwrap();
    validate(&request).unwrap();
    assert_eq!(request["payload"]["origin"]["id"], "fixture-b");
    assert_eq!(request["payload"]["target"]["id"], "fixture-c");
    let constraints = &request["payload"]["constraints"];
    assert_eq!(constraints["minimum_communication_gain"], 0.8);
    assert_eq!(constraints["observed_communication_gain"], 0.5);
    assert_eq!(constraints["communication_requirement_met"], false);

    let mut silent = communication(1.0, "NOMINAL");
    silent["payload"]["links"] = json!([]);
    assert!(build_levi_request(&stellar, Some(&silent), 0, 1, 0.8).is_err());
    assert!(build_levi_request(&stellar, Some(&communication(1.0, "NOMINAL")), 0, 7, 0.8).is_err());
}

#[test]
fn aegis_case_follows_the_policy() {
    let tactical = fixture("tactical_state.json");
    let policy = policy("aegis_from_nexus.example.json");
    let case = build_aegis_case(
        Some(&tactical),
        Some(&communication(0.5, "DEGRADED")),
        &policy,
    )
    .unwrap();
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
    assert!(build_aegis_case(Some(&tactical), Some(&partial), &policy)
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

#[test]
fn levi_geometry_is_explicit_and_needs_a_working_link() {
    let geometry = policy("levi_geometry.example.json");
    let request = |gain| {
        build_levi_request(
            &fixture("stellar_system.json"),
            Some(&communication(gain, "NOMINAL")),
            0,
            1,
            0.8,
        )
        .unwrap()
    };
    let transfer = levi_transfer_request(&request(0.9), &geometry).unwrap();
    assert_eq!(transfer["schema"], "levi.transfer_request.v1");
    assert_eq!(transfer["departure"]["semimajor_axis_km"], 149_597_870.7);
    assert_eq!(transfer["arrival"]["true_anomaly_deg"], 150.0);
    assert_eq!(transfer["time_of_flight_s"], 260.0 * 86_400.0);
    // One year for a planet at 1 au around one solar mass checks the units.
    let mu = transfer["mu_km3_s2"].as_f64().unwrap();
    let year = std::f64::consts::TAU * (149_597_870.7f64.powi(3) / mu).sqrt() / 86_400.0;
    assert!((year - 365.2569).abs() < 1e-3, "{year}");

    assert!(levi_transfer_request(&request(0.5), &geometry)
        .unwrap_err()
        .contains("0.5"));
    let mut incomplete = geometry.clone();
    incomplete["arrival"] = json!({"true_anomaly_deg": 150.0});
    let error = levi_transfer_request(&request(0.9), &incomplete).unwrap_err();
    assert!(error.contains("policy arrival"), "{error}");
}

#[test]
fn aegis_case_needs_only_one_of_its_inputs() {
    let policy = policy("aegis_from_nexus.example.json");
    let tactical = fixture("tactical_state.json");
    let alone = build_aegis_case(Some(&tactical), None, &policy).unwrap();
    let nominal = communication(1.0, "NOMINAL");
    let both = build_aegis_case(Some(&tactical), Some(&nominal), &policy).unwrap();
    assert_eq!(alone, both);

    // 0.000025 per hour for an unknown type, times 1.5 for a degraded link.
    let degraded = communication(0.5, "DEGRADED");
    let links = build_aegis_case(None, Some(&degraded), &policy).unwrap();
    assert_eq!(
        links.matches("failure_rate_per_hour = 3.75").count(),
        2,
        "{links}"
    );
    assert!(links.contains("id = \"A-001\"") && links.contains("id = \"A-002\""));

    assert!(build_aegis_case(None, None, &policy).is_err());
}

#[test]
fn levi_request_without_a_link_has_no_requirement() {
    let request = build_levi_request(&fixture("stellar_system.json"), None, 0, 1, 0.8).unwrap();
    validate(&request).unwrap();
    assert_eq!(
        request["payload"]["constraints"],
        json!({"mu_star_mass_solar": 1.0})
    );
    levi_transfer_request(&request, &policy("levi_geometry.example.json")).unwrap();
}
