use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use nexus_integration::contracts::{nexus_root, read_json};
use nexus_integration::link::link;
use nexus_integration::record::record;
use serde_json::{json, Value};

const PROJECTS: [&str; 9] = [
    "AEGIS", "ASTRA", "BEAM", "EDEN", "ETHOS", "GAIA", "LEVI", "SCALE", "SPARTAN",
];

fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("nexus-link-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

/// A small output of each project, in the format that its program writes.
fn output(project: &str, directory: &Path) -> PathBuf {
    let fixtures = nexus_root().join("integration/fixtures");
    let text = match project {
        "ASTRA" => return fixtures.join("stellar_system.json"),
        "ETHOS" => return fixtures.join("semantic_profile.json"),
        "AEGIS" => json!({"schema": "aegis.analysis.v1", "system_reliability": 0.5}).to_string(),
        "BEAM" => json!({"gains": [1.0, 0.5]}).to_string(),
        "EDEN" => "generation,population_size,egoist_fraction,altruist_fraction,\
            utilitarian_fraction,reciprocal_fraction,cooperation_rate,mean_energy,\
            strategy_diversity\n40,120,0.1,0.2,0.3,0.4,0.5,100.0,1.2\n"
            .into(),
        "GAIA" => json!({
            "schema": "nexus.habitability.v1",
            "producer": {"project": "GAIA", "version": "1.0.0"},
            "payload": {"system_id": "s", "targets": [
                {"planet_id": "b", "esi_proxy": 0.5},
                {"planet_id": "c", "esi_proxy": null},
            ]},
        })
        .to_string(),
        "LEVI" => json!({"schema": "levi.transfer.v1", "status": "ok", "total_delta_v_km_s": 10.0})
            .to_string(),
        "SCALE" => json!({"schema": "scale.rolls.v1", "rolls": [{"total": 7}]}).to_string(),
        _ => "SCOUT     A-001     09000500\nRELAY     A-002     07000800\n".into(),
    };
    let file = directory.join(project);
    fs::write(&file, text).unwrap();
    file
}

fn example(from: &str, to: &str) -> Value {
    read_json(&nexus_root().join(format!(
        "integration/policies/link_{}_{}.example.json",
        from.to_lowercase(),
        to.to_lowercase()
    )))
    .unwrap()
}

#[test]
fn every_pair_has_one_policy_that_works() {
    let directory = scratch("pairs");
    let mut pairs = BTreeSet::new();
    for entry in fs::read_dir(nexus_root().join("integration/policies")).unwrap() {
        let path = entry.unwrap().path();
        if !path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("link_")
        {
            continue;
        }
        let policy = read_json(&path).unwrap();
        let (from, to) = (
            policy["from"].as_str().unwrap(),
            policy["to"].as_str().unwrap(),
        );
        assert_eq!(
            policy,
            example(from, to),
            "{} has another pair",
            path.display()
        );
        let description = policy["description"].as_str().unwrap();
        assert!(
            description.contains("scenario choice"),
            "{}",
            path.display()
        );
        let linked = link(&policy, &output(from, &directory), None)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(
            linked.moved.len(),
            policy["values"].as_array().unwrap().len()
        );
        assert!(!linked.text.is_empty());
        for value in policy["values"].as_array().unwrap() {
            assert!(value["units"].is_string(), "{}: no units", path.display());
        }
        let pair = BTreeSet::from([from.to_string(), to.to_string()]);
        assert!(pairs.insert(pair), "{} repeats a pair", path.display());
    }
    assert_eq!(pairs.len(), PROJECTS.len() * (PROJECTS.len() - 1) / 2);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn each_writer_uses_the_format_of_its_project() {
    let directory = scratch("writers");
    let text = |from: &str, to: &str| {
        link(&example(from, to), &output(from, &directory), None)
            .unwrap()
            .text
    };
    // Mean integrity 80: 1e-3 - 9e-6 * 80.
    let case: Value = serde_json::from_str(&text("SPARTAN", "AEGIS")).unwrap();
    let rate = case["components"][0]["failure_rate_per_hour"]
        .as_f64()
        .unwrap();
    assert!((rate - 2.8e-4).abs() < 1e-15, "{rate}");
    // 120 agents for a reliability of 0.5 would be 100.
    let eden = text("AEGIS", "EDEN");
    assert!(
        eden.starts_with("[simulation]\npopulation_size = 100\n"),
        "{eden}"
    );
    assert!(
        eden.contains("\n[initial_doctrine_fractions]\nEgoist = 0.25\n"),
        "{eden}"
    );
    // 10 - 9 * 0.5 = 5.5 dice, which rounds away from zero.
    assert_eq!(text("AEGIS", "SCALE"), "roll --seed 42 event=6d6\n");
    assert_eq!(text("SCALE", "SPARTAN"), "SCOUT     A-001     09300500\n");
    assert_eq!(
        text("ASTRA", "GAIA"),
        "pl_name,hostname,discoverymethod,pl_rade,pl_bmasse,pl_eqt,pl_orbper,st_teff\n\
         Scenario b,Scenario,NEXUS scenario,1.0,1.0,255.0,365.25,5772.0\n"
    );
    // One planet of two has no score, but both count: 20 + 10 * 2 generations.
    assert!(text("GAIA", "EDEN").contains("generations = 40\n"));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn limits_apply_and_are_reported() {
    let directory = scratch("limits");
    let mut policy = example("LEVI", "AEGIS");
    policy["values"][0]["maximum"] = json!(500);
    let linked = link(&policy, &output("LEVI", &directory), None).unwrap();
    assert!(linked.moved[0].limited);
    assert_eq!(
        (linked.moved[0].read, linked.moved[0].written),
        (10.0, 500.0)
    );

    let mut roll = example("AEGIS", "SCALE");
    roll["template"]["rolls"]["event"]["modifier"] = json!(-2);
    let input = output("AEGIS", &directory);
    let text = link(&roll, &input, None).unwrap().text;
    assert_eq!(text, "roll --seed 42 event=6d6-2\n");
    let text = link(&roll, &input, Some(7)).unwrap().text;
    assert_eq!(text, "roll --seed 7 event=6d6-2\n");
    let eden = link(&example("AEGIS", "EDEN"), &input, Some(7))
        .unwrap()
        .text;
    assert!(eden.contains("seed = 7\n"), "{eden}");
    // BEAM has nothing random.
    let error = link(
        &example("SPARTAN", "BEAM"),
        &output("SPARTAN", &directory),
        Some(7),
    );
    assert!(error.unwrap_err().contains("no seed"));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn wrong_policies_are_errors() {
    let directory = scratch("wrong");
    let input = output("SPARTAN", &directory);
    let fails = |change: &dyn Fn(&mut Value), expected: &str| {
        let mut policy = example("SPARTAN", "BEAM");
        change(&mut policy);
        let error = link(&policy, &input, None).unwrap_err();
        assert!(error.contains(expected), "{error}");
    };
    fails(&|p| p["to"] = json!("SPARTAN"), "twice");
    fails(&|p| p["to"] = json!("ETHOS"), "only be the source");
    fails(&|p| p["to"] = json!("CORTEX"), "CORTEX");
    fails(&|p| p["from"] = json!("LEVI"), "SPARTAN:");
    fails(&|p| p["valeus"] = json!([]), "valeus");
    fails(&|p| p["values"] = json!([]), "moves no values");
    fails(&|p| p["values"][0]["scael"] = json!(1), "scael");
    fails(&|p| p["values"][0]["scale"] = json!("1"), "scale");
    fails(&|p| p["values"][0]["minimum"] = Value::Null, "minimum");
    fails(
        &|p| p["values"][0]["minimum"] = json!(1e9),
        "above the maximum",
    );
    fails(&|p| p["values"][0]["reduce"] = Value::Null, "2 numbers");
    fails(&|p| p["values"][0]["reduce"] = json!("median"), "median");
    fails(
        &|p| p["values"][0]["source"] = json!("/payload/none"),
        "/payload/none",
    );
    fails(
        &|p| p["values"][0]["source"] = json!("/payload/assets/0/id"),
        "not a number",
    );
    fails(
        &|p| p["values"][0]["target"] = json!("/cases/3/target_deg"),
        "template",
    );
    fails(
        &|p| p["values"] = json!([p["values"][0], p["values"][0]]),
        "twice",
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_failed_transfer_does_not_reach_another_project() {
    let directory = scratch("failed");
    let file = directory.join("levi.json");
    fs::write(
        &file,
        r#"{"schema": "levi.transfer.v1", "status": "no convergence"}"#,
    )
    .unwrap();
    let error = link(&example("LEVI", "EDEN"), &file, None).unwrap_err();
    assert!(error.contains("no convergence"), "{error}");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_record_describes_the_files_of_one_project() {
    let directory = scratch("record");
    let file = directory.join("gains.json");
    fs::write(&file, "abc").unwrap();
    let run = directory.join("runs/beam-output");
    record("BEAM", &run, std::slice::from_ref(&file)).unwrap();

    let manifest = read_json(&run.join("manifest.json")).unwrap();
    assert_eq!(manifest["schema"], "hermes.run_manifest.v1");
    assert_eq!(manifest["run_id"], "beam-output");
    let artifact = &manifest["steps"][0]["artifacts"][0];
    assert_eq!(artifact["size_bytes"], 3);
    // SHA-256 of "abc", from FIPS 180-2.
    assert_eq!(
        artifact["sha256"],
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        fs::read_to_string(artifact["path"].as_str().unwrap()).unwrap(),
        "abc"
    );
    let telemetry = fs::read_to_string(run.join("telemetry.jsonl")).unwrap();
    assert_eq!(telemetry.lines().count(), 4);

    assert!(
        record("BEAM", &run, std::slice::from_ref(&file)).is_err(),
        "the run exists"
    );
    assert!(record("CORTEX", &directory.join("x"), std::slice::from_ref(&file)).is_err());
    assert!(record("BEAM", &directory.join("x"), &[]).is_err());
    assert!(record("BEAM", &directory.join("x"), &[file.clone(), file]).is_err());
    assert!(!directory.join("x").exists());
    fs::remove_dir_all(directory).unwrap();
}
