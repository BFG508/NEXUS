//! The connections between pairs of projects, with their real programs.
//!
//! The test needs every runtime of NEXUS, so it only runs when asked:
//!
//!     NEXUS_ATLAS=path/to/atlas cargo test --manifest-path integration/Cargo.toml \
//!         --test native_pairs -- --ignored --nocapture
//!
//! Nine programs write one output each, 36 policies link the pairs, and the
//! program of each target reads what the link wrote. Then ATLAS verifies a
//! record of each output, without HERMES. Nothing outside the temporary
//! directory changes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

use nexus_integration::adapters::{
    build_levi_request, levi_transfer_request, spartan_snapshot, stellar_to_gaia_csv,
};
use nexus_integration::contracts::{load, nexus_root, read_json, read_text, write_text};
use nexus_integration::link::{link, read_output};
use nexus_integration::record::record;
use serde_json::Value;

const EDEN_START: &str = "[simulation]\npopulation_size = 120\ngenerations = 40\nseed = 42\n\n\
    [initial_doctrine_fractions]\nEgoist = 0.25\nAltruist = 0.25\n\
    Utilitarian = 0.25\nStrictReciprocal = 0.25\n";

/// A shell command that starts at the root of NEXUS. A failure or a message on
/// standard error that looks like a warning stops the test.
fn sh(script: &str, arguments: &[&str]) {
    let output = Command::new("sh")
        .args(["-ec", script, "sh"])
        .args(arguments)
        .current_dir(nexus_root())
        .output()
        .expect("sh starts");
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{script}\n{text}");
    assert!(!text.to_lowercase().contains("warning"), "{script}\n{text}");
}

/// Run a Julia script once per pair of input and output, in one process.
fn julia(script: &str, jobs: &[(String, String)]) {
    let code = "script = popfirst!(ARGS); jobs = copy(ARGS); \
        for i in 1:2:length(jobs); empty!(ARGS); append!(ARGS, jobs[i:i+1]); \
        include(abspath(script)); end";
    let mut arguments = vec![code, script];
    for (input, output) in jobs {
        arguments.extend([input.as_str(), output]);
    }
    sh("julia -e \"$@\"", &arguments);
}

fn matlab(jobs: &[(String, String)]) {
    let calls: String = jobs
        .iter()
        .map(|(input, output)| format!("solveTransfer('{input}', '{output}'); "))
        .collect();
    sh(
        "matlab -batch \"$1\"",
        &[&format!("addpath('LEVI/src'); {calls}")],
    );
}

fn sbt(jobs: &[(String, String)]) {
    let runs: Vec<String> = jobs
        .iter()
        .map(|(arguments, output)| format!("run {arguments} --output {output}"))
        .collect();
    let runs: Vec<&str> = runs.iter().map(String::as_str).collect();
    sh("cd SCALE; sbt \"$@\"", &runs);
}

fn gaia(catalog: &str, output: &str) {
    sh(
        "cd GAIA; Rscript scripts/process_data.R --input=\"$1\" --output=\"$2.csv\"; \
         Rscript ../integration/adapters/gaia_export_habitability.R \"$2.csv\" \"$2\"",
        &[catalog, output],
    );
}

fn beam(request: &str, output: &str) {
    sh(
        "cd BEAM/src; PYTHONDONTWRITEBYTECODE=1 python3 -m beam < \"$1\" > \"$2\"",
        &[request, output],
    );
}

fn aegis(case: &str, output: &str) {
    sh(
        "cargo run --quiet --locked --manifest-path AEGIS/Cargo.toml -- analyze \"$1\" --output \"$2\"",
        &[case, output],
    );
}

/// Build the COBOL programs, start a database in `directory` and take a snapshot.
fn spartan(directory: &str, output: &str) {
    sh(
        "run() { cargo run --quiet --locked --manifest-path SPARTAN/Cargo.toml -- \"$@\"; }; \
         run build \"$1\"; run generate --output \"$1/spartan_init.txt\" --records 6 --seed 42; \
         cd \"$1\"; ./spartan_core --init; ./spartan_snapshot_tool; cp spartan_snapshot.txt \"$2\"",
        &[directory, output],
    );
}

#[test]
#[ignore = "needs every runtime of NEXUS"]
fn every_pair_works_with_its_real_programs() {
    let atlas = std::env::var("NEXUS_ATLAS").expect("NEXUS_ATLAS is the path of the atlas program");
    let root = std::env::temp_dir().join(format!("nexus-pairs-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let path = |name: &str| root.join(name).to_str().unwrap().to_string();

    // One output per project.
    let output: BTreeMap<&str, String> = [
        ("AEGIS", "aegis.json"),
        ("ASTRA", "astra.json"),
        ("BEAM", "beam.json"),
        ("EDEN", "eden.csv"),
        ("ETHOS", "ethos"),
        ("GAIA", "gaia.json"),
        ("LEVI", "levi.json"),
        ("SCALE", "scale.json"),
        ("SPARTAN", "spartan.txt"),
    ]
    .map(|(project, file)| (project, path(file)))
    .into();
    thread::scope(|scope| {
        scope.spawn(|| {
            aegis("AEGIS/examples/example.json", &output["AEGIS"]);
            spartan(&path("spartan"), &output["SPARTAN"]);
            let request = path("beam_request.json");
            let case = r#"{"cases": [{"target_deg": 75, "realized_angle_deg": 78}]}"#;
            write_text(Path::new(&request), case).unwrap();
            beam(&request, &output["BEAM"]);
            sbt(&[("roll --seed 42 losses=2d6".into(), output["SCALE"].clone())]);
        });
        scope.spawn(|| {
            julia(
                "integration/adapters/astra_to_nexus.jl",
                &[("42".into(), output["ASTRA"].clone())],
            );
            let start = path("eden.toml");
            write_text(Path::new(&start), EDEN_START).unwrap();
            julia(
                "EDEN/scripts/run_configured.jl",
                &[(start, output["EDEN"].clone())],
            );
            let system = load(Path::new(&output["ASTRA"]), "nexus.stellar_system.v1").unwrap();
            let catalog = path("catalog.csv");
            write_text(Path::new(&catalog), &stellar_to_gaia_csv(&system).unwrap()).unwrap();
            gaia(&catalog, &output["GAIA"]);
        });
        scope.spawn(|| {
            sh(
                "sed -e \"s|^root = .*|root = \\\"$PWD/ETHOS\\\"|\" \
                 -e \"s|^results_dir = .*|results_dir = \\\"$1\\\"|\" \
                 ETHOS/config/pipeline_test.toml > \"$1.toml\"; \
                 julia --project=ETHOS ETHOS/scripts/run_pipeline.jl \"$1.toml\"",
                &[&output["ETHOS"]],
            );
        });
        scope.spawn(|| {
            let integration = nexus_root().join("integration");
            let system = read_json(&integration.join("fixtures/stellar_system.json")).unwrap();
            let policy =
                read_json(&integration.join("policies/levi_geometry.example.json")).unwrap();
            let request = build_levi_request(&system, None, 0, 1, 0.0).unwrap();
            let request = levi_transfer_request(&request, &policy).unwrap();
            let file = path("levi_request.json");
            write_text(Path::new(&file), &request.to_string()).unwrap();
            matlab(&[(file, output["LEVI"].clone())]);
        });
    });

    // One input per pair, grouped by the project that reads it.
    let mut jobs: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for policy in policies() {
        let (from, to) = (
            policy["from"].as_str().unwrap(),
            policy["to"].as_str().unwrap(),
        );
        let linked = link(&policy, Path::new(&output[from]), None).unwrap();
        for moved in &linked.moved {
            println!(
                "{from} {} {} -> {to} {} {}",
                moved.source, moved.read, moved.target, moved.written
            );
        }
        let extension = match to {
            "EDEN" => "toml",
            "GAIA" => "csv",
            _ => "json",
        };
        let input = path(&format!("{from}_{to}.{extension}"));
        write_text(Path::new(&input), &linked.text).unwrap();
        jobs.entry(to.into())
            .or_default()
            .push((input, path(&format!("{from}_{to}.out"))));
    }
    assert_eq!(jobs.values().map(Vec::len).sum::<usize>(), 36);

    thread::scope(|scope| {
        scope.spawn(|| {
            for (case, result) in &jobs["AEGIS"] {
                aegis(case, result);
            }
            for (request, result) in &jobs["BEAM"] {
                beam(request, result);
            }
            for (queue, result) in &jobs["SPARTAN"] {
                sh(
                    "cp \"$2\" \"$1/spartan_import.txt\"; cd \"$1\"; ./spartan_import_tool; \
                     ./spartan_snapshot_tool; cp spartan_snapshot.txt \"$3\"",
                    &[&path("spartan"), queue, result],
                );
                let wanted = spartan_snapshot(&read_text(Path::new(queue)).unwrap(), None).unwrap();
                let stored =
                    spartan_snapshot(&read_text(Path::new(result)).unwrap(), None).unwrap();
                let stored = stored["payload"]["assets"].as_array().unwrap();
                assert!(stored.contains(&wanted["payload"]["assets"][0]), "{queue}");
            }
            let rolls: Vec<(String, String)> = jobs["SCALE"]
                .iter()
                .map(|(input, result)| {
                    let arguments = read_text(Path::new(input)).unwrap();
                    (arguments.trim().to_string(), result.clone())
                })
                .collect();
            sbt(&rolls);
        });
        scope.spawn(|| julia("integration/adapters/astra_to_nexus.jl", &jobs["ASTRA"]));
        scope.spawn(|| julia("EDEN/scripts/run_configured.jl", &jobs["EDEN"]));
        scope.spawn(|| {
            for (catalog, result) in &jobs["GAIA"] {
                gaia(catalog, result);
            }
            matlab(&jobs["LEVI"]);
        });
    });
    for (project, all) in &jobs {
        for (input, result) in all {
            read_output(project, Path::new(result), &Value::Null)
                .unwrap_or_else(|error| panic!("{input}: {error}"));
        }
    }

    // ATLAS reads the output of one project, and HERMES takes no part.
    for (project, result) in &output {
        let mut file = PathBuf::from(result);
        if file.is_dir() {
            file = file.join("tables/semantic_shift.csv");
        }
        let run = root.join("records").join(project);
        record(project, &run, &[file]).unwrap();
        sh(
            "\"$1\" validate \"$2\"; \"$1\" artifacts --verify \"$2\"",
            &[&atlas, run.to_str().unwrap()],
        );
    }
    fs::remove_dir_all(&root).unwrap();
}

fn policies() -> Vec<Value> {
    let mut found: Vec<PathBuf> = fs::read_dir(nexus_root().join("integration/policies"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("link_")
        })
        .collect();
    found.sort();
    found.iter().map(|path| read_json(path).unwrap()).collect()
}
