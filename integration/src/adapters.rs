//! Translations between project formats and NEXUS contracts.
//!
//! An adapter changes the format of a value. It never computes what a project
//! owns: BEAM gains, for example, come from running BEAM.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{json, Map, Value};

use crate::contracts::{self, integration_producer, nexus_root, producer, Result};

const DOCTRINES: [&str; 4] = ["Egoist", "Altruist", "Utilitarian", "StrictReciprocal"];
const GENES: [&str; 4] = [
    "base_cooperation",
    "reciprocity",
    "other_regard",
    "forgiveness",
];

/// Largest delta-v that SPARTAN stores, in m/s (`PIC 9(05)`).
const MAX_DELTA_V: i64 = 99_999;

/// Normalized gain from which a link counts as nominal.
pub const NOMINAL_GAIN: f64 = 0.8;

fn list<'a>(value: &'a Value, path: &str) -> &'a [Value] {
    value
        .pointer(path)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn number(value: &Value, field: &str) -> Result<f64> {
    value[field]
        .as_f64()
        .filter(|number| number.is_finite())
        .ok_or_else(|| format!("{field:?} must be a number, got {}", value[field]))
}

fn text<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value[field]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("{field:?} must be a non-empty string, got {}", value[field]))
}

/// JSON Schema counts 5.0 as an integer, so accept it here too.
fn integer(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| value.as_f64().unwrap_or(0.0) as i64)
}

fn toml_string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if other.is_control() => out.push_str(&format!("\\u{:04X}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Apply a SCALE event to SPARTAN assets.
///
/// Without `asset_ids` the event reaches every asset. An empty list reaches
/// none, and an identifier that does not exist is an error.
pub fn apply_scale_event(tactical: &Value, event: &Value) -> Result<Value> {
    contracts::expect(tactical, "nexus.tactical_state.v1")?;
    contracts::expect(event, "nexus.stochastic_event.v1")?;
    let modifiers = &event["payload"]["modifiers"];
    let targets: Option<HashSet<&str>> = modifiers
        .get("asset_ids")
        .and_then(Value::as_array)
        .map(|ids| ids.iter().filter_map(Value::as_str).collect());
    if let Some(targets) = &targets {
        let known: HashSet<&str> = list(tactical, "/payload/assets")
            .iter()
            .filter_map(|asset| asset["id"].as_str())
            .collect();
        let mut unknown: Vec<&&str> = targets.difference(&known).collect();
        unknown.sort();
        if !unknown.is_empty() {
            return Err(format!("the event names unknown assets: {unknown:?}"));
        }
    }

    let integrity = integer(&modifiers["integrity_delta"]);
    let delta_v = integer(&modifiers["delta_v_delta"]);
    let mut result = tactical.clone();
    for asset in result["payload"]["assets"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        let id = asset["id"].as_str().unwrap_or_default();
        if targets
            .as_ref()
            .is_some_and(|targets| !targets.contains(id))
        {
            continue;
        }
        asset["integrity"] = integer(&asset["integrity"])
            .saturating_add(integrity)
            .clamp(0, 100)
            .into();
        asset["delta_v"] = integer(&asset["delta_v"])
            .saturating_add(delta_v)
            .clamp(0, MAX_DELTA_V)
            .into();
    }
    result["producer"] = integration_producer();
    result["producer"]["source_event"] = event["payload"]["event_id"].clone();
    result["producer"]["source_state"] = tactical["producer"].clone();
    Ok(result)
}

/// Ask BEAM for the gain of every link.
///
/// SPARTAN does not store pointing, so an asset without angles is an error
/// instead of a perfect link.
pub fn beam_from_tactical(tactical: &Value, frequency_hz: f64, python: &str) -> Result<Value> {
    contracts::expect(tactical, "nexus.tactical_state.v1")?;
    let mut cases = Vec::new();
    for asset in list(tactical, "/payload/assets") {
        let angle = |field: &str| {
            asset[field].as_f64().ok_or_else(|| {
                format!(
                    "asset {} has no {field}; add a pointing policy to the snapshot",
                    asset["id"]
                )
            })
        };
        let target = angle("beam_target_deg")?;
        cases.push(json!({
            "target_deg": target,
            "realized_angle_deg": target + angle("pointing_error_deg")?,
        }));
    }
    let answer = run_beam(
        &json!({"frequency_hz": frequency_hz, "cases": cases}),
        python,
    )?;
    let gains = list(&answer, "/gains");
    if gains.len() != cases.len() {
        return Err(format!(
            "BEAM returned {} gains for {} cases",
            gains.len(),
            cases.len()
        ));
    }
    let mut links = Vec::new();
    for ((asset, case), gain) in list(tactical, "/payload/assets")
        .iter()
        .zip(&cases)
        .zip(gains)
    {
        let value = gain
            .as_f64()
            .ok_or_else(|| format!("BEAM returned an invalid gain: {gain}"))?;
        links.push(json!({
            "asset_id": asset["id"],
            "target_deg": case["target_deg"],
            "realized_angle_deg": case["realized_angle_deg"],
            "normalized_array_gain": value,
            "status": if value >= NOMINAL_GAIN { "NOMINAL" } else { "DEGRADED" },
        }));
    }
    Ok(json!({
        "schema": "nexus.communication_state.v1",
        "producer": producer("BEAM")?,
        "payload": {"links": links, "frequency_hz": frequency_hz},
    }))
}

fn run_beam(request: &Value, python: &str) -> Result<Value> {
    let mut child = Command::new(python)
        .args(["-m", "beam"])
        .current_dir(nexus_root().join("BEAM"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start BEAM with {python}: {error}"))?;
    let written = child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(request.to_string().as_bytes());
    let output = child
        .wait_with_output()
        .map_err(|error| format!("BEAM: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "BEAM failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    written.map_err(|error| format!("cannot send the request to BEAM: {error}"))?;
    serde_json::from_slice(&output.stdout).map_err(|error| format!("BEAM output: {error}"))
}

/// Build an AEGIS case from tactical and communication state.
///
/// Integrity and link status are not failure rates. The policy states the
/// mapping, and this function only applies it.
pub fn build_aegis_case(tactical: &Value, communication: &Value, policy: &Value) -> Result<String> {
    contracts::expect(tactical, "nexus.tactical_state.v1")?;
    contracts::expect(communication, "nexus.communication_state.v1")?;
    let assets = list(tactical, "/payload/assets");
    if assets.is_empty() {
        return Err("the tactical state contains no assets".into());
    }
    let links: HashMap<&str, &str> = list(communication, "/payload/links")
        .iter()
        .filter_map(|link| Some((link["asset_id"].as_str()?, link["status"].as_str()?)))
        .collect();
    let rates = &policy["asset_failure_rate_per_hour"];
    let integrity_factor = number(policy, "integrity_loss_rate_multiplier_per_percent")?;
    let degraded = number(policy, "communication_degraded_multiplier")?;
    let failed = number(policy, "communication_failed_multiplier")?;
    let repair = number(policy, "repair_rate_per_hour")?;
    let whole = |field: &str| {
        policy[field].as_u64().ok_or_else(|| {
            format!(
                "{field:?} must be a non-negative integer, got {}",
                policy[field]
            )
        })
    };

    let mut out = format!(
        "name = {}\nmission_hours = {:?}\narchitecture = {}\nmonte_carlo_runs = {}\nseed = {}\n",
        toml_string(text(policy, "policy_id")?),
        number(policy, "mission_hours")?,
        toml_string(text(policy, "architecture")?),
        whole("monte_carlo_runs")?,
        whole("seed")?,
    );
    if policy["architecture"] == "k_out_of_n" {
        out.push_str(&format!(
            "minimum_operational = {}\n",
            whole("minimum_operational")?
        ));
    }
    for asset in assets {
        let id = text(asset, "id")?;
        let kind = text(asset, "type")?;
        let base = number(
            rates,
            if rates.get(kind).is_some() {
                kind
            } else {
                "default"
            },
        )?;
        let link = match links.get(id) {
            Some(&"DEGRADED") => degraded,
            Some(&"FAILED") => failed,
            Some(_) => 1.0,
            None => return Err(format!("asset {id:?} has no communication link")),
        };
        let rate = base * (1.0 + (100.0 - number(asset, "integrity")?) * integrity_factor) * link;
        out.push_str(&format!(
            "\n[[components]]\nid = {}\ndistribution = \"exponential\"\n\
             failure_rate_per_hour = {rate:?}\nrepair_rate_per_hour = {repair:?}\n",
            toml_string(id),
        ));
    }
    Ok(out)
}

/// Build a LEVI request between two planets.
///
/// `minimum_gain` is what the scenario requires. The observed gain travels next
/// to it, so a consumer can see whether the requirement is met.
pub fn build_levi_request(
    stellar: &Value,
    communication: &Value,
    origin: usize,
    target: usize,
    minimum_gain: f64,
) -> Result<Value> {
    contracts::expect(stellar, "nexus.stellar_system.v1")?;
    contracts::expect(communication, "nexus.communication_state.v1")?;
    if origin == target {
        return Err("origin and target must be different planets".into());
    }
    let planets = list(stellar, "/payload/planets");
    let body = |index: usize| {
        let planet = planets.get(index).ok_or_else(|| {
            format!(
                "planet index {index} is out of range; the system has {}",
                planets.len()
            )
        })?;
        Ok::<Value, String>(json!({
            "id": planet["id"],
            "semimajor_axis_au": planet["semimajor_axis_au"],
            "eccentricity": planet["eccentricity"],
        }))
    };
    let observed = list(communication, "/payload/links")
        .iter()
        .filter_map(|link| link["normalized_array_gain"].as_f64())
        .reduce(f64::min)
        .ok_or("the communication state has no links")?;
    Ok(json!({
        "schema": "nexus.trajectory_request.v1",
        "producer": integration_producer(),
        "payload": {
            "origin": body(origin)?,
            "target": body(target)?,
            "constraints": {
                "minimum_communication_gain": minimum_gain,
                "observed_communication_gain": observed,
                "communication_requirement_met": observed >= minimum_gain,
                "mu_star_mass_solar": stellar["payload"]["star"]["mass_solar"],
            },
        },
    }))
}

type Row = HashMap<String, String>;

fn rows(path: &Path) -> Result<Vec<Row>> {
    let fail = |error: csv::Error| format!("{}: {error}", path.display());
    let mut reader = csv::Reader::from_path(path).map_err(fail)?;
    reader.deserialize().map(|row| row.map_err(fail)).collect()
}

fn cell<'a>(row: &'a Row, column: &str) -> Result<&'a str> {
    row.get(column)
        .map(|value| value.trim())
        .ok_or_else(|| format!("missing column {column:?}"))
}

fn finite(row: &Row, column: &str) -> Result<f64> {
    let value = cell(row, column)?;
    value
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
        .ok_or_else(|| format!("column {column:?} must be a number, got {value:?}"))
}

/// Empty and NaN cells mean "not measured", so they become null.
fn measured(row: Option<&Row>, column: &str) -> Result<Value> {
    let Some(row) = row else {
        return Ok(Value::Null);
    };
    match cell(row, column)? {
        "" | "NaN" | "nan" | "missing" => Ok(Value::Null),
        _ => finite(row, column).map(Value::from),
    }
}

fn count(row: &Row, column: &str) -> Result<i64> {
    let value = finite(row, column)?;
    if value < 0.0 || value.fract() != 0.0 {
        return Err(format!(
            "column {column:?} must be a non-negative integer, got {value}"
        ));
    }
    Ok(value as i64)
}

/// Export the last row of an EDEN metrics table.
pub fn eden_export_state(metrics: &Path) -> Result<Value> {
    let rows = rows(metrics)?;
    let row = rows.last().ok_or("the EDEN metrics table is empty")?;
    Ok(json!({
        "schema": "nexus.society_state.v1",
        "producer": producer("EDEN")?,
        "payload": {
            "generation": count(row, "generation")?,
            "population_size": count(row, "population_size")?,
            "doctrine_fractions": {
                "Egoist": finite(row, "egoist_fraction")?,
                "Altruist": finite(row, "altruist_fraction")?,
                "Utilitarian": finite(row, "utilitarian_fraction")?,
                "StrictReciprocal": finite(row, "reciprocal_fraction")?,
            },
            "cooperation_rate": finite(row, "cooperation_rate")?,
            "mean_energy": finite(row, "mean_energy")?,
            "strategy_diversity": finite(row, "strategy_diversity")?,
        },
    }))
}

/// Translate an EDEN initialization into the TOML of `run_configured.jl`.
pub fn eden_initialization_to_config(value: &Value, generations: u32, seed: u32) -> Result<String> {
    contracts::expect(value, "nexus.eden_initialization.v1")?;
    let payload = &value["payload"];
    let mut out = format!(
        "[simulation]\npopulation_size = {}\ngenerations = {generations}\nseed = {seed}\n\n\
         [initial_doctrine_fractions]\n",
        integer(&payload["population_size"]),
    );
    for name in DOCTRINES {
        let share = number(&payload["initial_doctrine_fractions"], name)?;
        out.push_str(&format!("{name} = {share:?}\n"));
    }
    for name in DOCTRINES {
        out.push_str(&format!("\n[genome_centers.{name}]\n"));
        for gene in GENES {
            let center = number(&payload["genome_centers"][name], gene)?;
            out.push_str(&format!("{gene} = {center:?}\n"));
        }
    }
    out.push_str(&format!(
        "\n[provenance]\nmapping_policy = {}\nsource_schema = {}\n",
        toml_string(text(&payload["mapping_policy"], "policy_id")?),
        toml_string(text(value, "schema")?),
    ));
    Ok(out)
}

/// Version that produced the results, as `run_metadata.toml` records it.
fn ethos_version(results: &Path) -> Result<String> {
    let path = results.join("run_metadata.toml");
    contracts::read_text(&path)?
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "ethos_version")
        .map(|(_, value)| value.trim().trim_matches('"').to_string())
        .filter(|version| !version.is_empty())
        .ok_or_else(|| format!("{}: missing ethos_version", path.display()))
}

/// Package ETHOS result tables without interpreting them.
pub fn ethos_export_profile(results: &Path, reference: &str, target: &str) -> Result<Value> {
    let tables = results.join("tables");
    let index = |file: &str| -> Result<HashMap<(String, String), Row>> {
        rows(&tables.join(file))?
            .into_iter()
            .map(|row| {
                Ok((
                    (cell(&row, "group")?.into(), cell(&row, "concept")?.into()),
                    row,
                ))
            })
            .collect()
    };
    let frequencies = index("concept_frequency.csv")?;
    let valences = index("contextual_valence.csv")?;

    let mut languages = HashSet::new();
    for row in rows(&tables.join("document_metadata.csv"))? {
        if [reference, target].contains(&cell(&row, "group")?) {
            languages.insert(cell(&row, "language")?.to_string());
        }
    }
    if languages.len() != 1 {
        return Err(format!(
            "{reference:?} and {target:?} must share one analysis language, got {languages:?}"
        ));
    }

    let mut concepts = Vec::new();
    for row in rows(&tables.join("semantic_shift.csv"))? {
        if cell(&row, "from_group")? != reference || cell(&row, "to_group")? != target {
            continue;
        }
        let concept = cell(&row, "concept")?;
        let at = |group: &str| (group.to_string(), concept.to_string());
        let sufficient = match cell(&row, "bootstrap_sufficient")? {
            "true" => true,
            "false" => false,
            other => {
                return Err(format!(
                    "bootstrap_sufficient must be true or false, got {other:?}"
                ))
            }
        };
        concepts.push(json!({
            "id": concept,
            "label": cell(&row, "label")?,
            "frequency_reference": measured(frequencies.get(&at(reference)), "frequency")?,
            "frequency_target": measured(frequencies.get(&at(target)), "frequency")?,
            "semantic_shift": measured(Some(&row), "shift")?,
            "ci_low": measured(Some(&row), "ci_lower")?,
            "ci_high": measured(Some(&row), "ci_upper")?,
            "bootstrap_sufficient": sufficient,
            "valid_bootstraps": count(&row, "valid_bootstraps")?,
            "anchors": count(&row, "anchors")?,
            "anchor_rank": count(&row, "anchor_rank")?,
            "valence_reference": measured(valences.get(&at(reference)), "valence")?,
            "valence_target": measured(valences.get(&at(target)), "valence")?,
        }));
    }
    if concepts.is_empty() {
        return Err(format!(
            "no ETHOS semantic-shift rows for {reference:?} -> {target:?}"
        ));
    }
    Ok(json!({
        "schema": "nexus.semantic_culture_profile.v1",
        "producer": {"project": "ETHOS", "version": ethos_version(results)?},
        "payload": {
            "analysis_language": languages.into_iter().next(),
            "comparison": {"reference": reference, "target": target},
            "concepts": concepts,
            "interpretation": "Text-derived semantic measurements only. Downstream use requires an \
                explicit mapping policy; semantic displacement is not treated as moral or causal evidence.",
        },
    }))
}

/// Genomes that the example mapping gives to each doctrine when the policy has none.
fn default_genome(doctrine: &str) -> Value {
    let genes = match doctrine {
        "Egoist" => [0.02, 0.05, 0.05, 0.02],
        "Altruist" => [0.98, 0.20, 0.90, 0.70],
        "Utilitarian" => [0.70, 0.25, 0.95, 0.50],
        _ => [0.95, 1.00, 0.35, 0.05],
    };
    GENES
        .iter()
        .map(|gene| gene.to_string())
        .zip(genes.map(Value::from))
        .collect::<Map<_, _>>()
        .into()
}

/// Bounded scenario signal: valence change plus supported semantic shift.
/// Rows without enough bootstrap support add no shift.
fn concept_signal(row: &Value) -> f64 {
    let valence = match (
        row["valence_reference"].as_f64(),
        row["valence_target"].as_f64(),
    ) {
        (Some(reference), Some(target)) => target - reference,
        _ => 0.0,
    };
    let shift = match row["bootstrap_sufficient"].as_bool() {
        Some(true) => row["semantic_shift"].as_f64().unwrap_or(0.0),
        _ => 0.0,
    };
    (valence + 0.25 * shift).tanh()
}

/// Apply an explicit mapping policy from ETHOS measurements to EDEN.
///
/// No scientific claim links a textual measurement to an ethical trait, so the
/// policy is a separate file and the output records it.
pub fn ethos_to_eden(profile: &Value, policy: &Value, population: u32) -> Result<Value> {
    contracts::expect(profile, "nexus.semantic_culture_profile.v1")?;
    let mut shares = BTreeMap::new();
    for name in DOCTRINES {
        shares.insert(name, number(&policy["baseline_doctrine_fractions"], name)?);
    }
    let maximum = match policy.get("maximum_fraction_adjustment") {
        Some(_) => number(policy, "maximum_fraction_adjustment")?,
        None => 0.15,
    };
    let weights = &policy["concept_weights"];
    for (concept, all) in weights.as_object().into_iter().flatten() {
        for doctrine in all.as_object().into_iter().flat_map(Map::keys) {
            if !shares.contains_key(doctrine.as_str()) {
                return Err(format!(
                    "unknown EDEN doctrine for {concept:?}: {doctrine:?}"
                ));
            }
            number(all, doctrine)?;
        }
    }
    let mut signals = Map::new();
    for concept in list(profile, "/payload/concepts") {
        let id = text(concept, "id")?;
        let signal = concept_signal(concept);
        signals.insert(id.into(), signal.into());
        for name in DOCTRINES {
            if let Some(weight) = weights[id][name].as_f64() {
                *shares.entry(name).or_default() += maximum * weight * signal;
            }
        }
    }
    let total: f64 = shares.values().map(|share| share.max(0.0)).sum();
    if total <= 0.0 {
        return Err("the mapping policy produced no doctrine mass".into());
    }
    let fractions: Map<String, Value> = shares
        .iter()
        .map(|(name, share)| (name.to_string(), (share.max(0.0) / total).into()))
        .collect();
    let genomes: Map<String, Value> = DOCTRINES
        .iter()
        .map(|name| {
            let given = policy.pointer(&format!("/genome_centers/{name}")).cloned();
            (
                name.to_string(),
                given.unwrap_or_else(|| default_genome(name)),
            )
        })
        .collect();
    Ok(json!({
        "schema": "nexus.eden_initialization.v1",
        "producer": integration_producer(),
        "payload": {
            "population_size": population,
            "initial_doctrine_fractions": fractions,
            "genome_centers": genomes,
            "mapping_policy": {
                "policy_id": text(policy, "policy_id")?,
                "description": policy["description"].as_str().unwrap_or_default(),
                "concept_signals": signals,
                "source_profile_schema": profile["schema"],
            },
        },
    }))
}

/// Normalize a SPARTAN fixed-width snapshot.
///
/// A record has 28 bytes: type (10), identifier (10), integrity (3) and
/// delta-v (5). `pointing` adds the angles that BEAM needs and SPARTAN lacks.
pub fn spartan_snapshot(snapshot: &str, pointing: Option<&Value>) -> Result<Value> {
    let mut assets = Vec::new();
    for (index, line) in snapshot.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_number = index + 1;
        let record = line.trim_end();
        if !record.is_ascii() || record.len() != 28 {
            return Err(format!(
                "line {line_number}: a record has 28 ASCII characters, got {line:?}"
            ));
        }
        let digits = |range: std::ops::Range<usize>| {
            let field = &record[range];
            if field.bytes().all(|byte| byte.is_ascii_digit()) {
                field.parse::<i64>().map_err(|error| error.to_string())
            } else {
                Err(format!("line {line_number}: {field:?} is not a number"))
            }
        };
        let id = record[10..20].trim();
        let mut asset = json!({
            "type": record[0..10].trim(),
            "id": id,
            "integrity": digits(20..23)?,
            "delta_v": digits(23..28)?,
        });
        if let Some(policy) = pointing {
            let angles = policy["assets"]
                .get(id)
                .or_else(|| policy.get("default"))
                .ok_or_else(|| format!("the pointing policy has no entry for asset {id:?}"))?;
            for field in ["beam_target_deg", "pointing_error_deg"] {
                asset[field] = number(angles, field)?.into();
            }
        }
        assets.push(asset);
    }
    let mut value = json!({
        "schema": "nexus.tactical_state.v1",
        "producer": producer("SPARTAN")?,
        "payload": {"assets": assets},
    });
    if let Some(policy) = pointing {
        value["payload"]["pointing_policy"] = text(policy, "policy_id")?.into();
    }
    contracts::validate(&value)?;
    Ok(value)
}

/// Translate a stellar system into the columns of the GAIA pipeline.
pub fn stellar_to_gaia_csv(stellar: &Value) -> Result<String> {
    contracts::expect(stellar, "nexus.stellar_system.v1")?;
    let star = &stellar["payload"]["star"];
    let plain = |value: &Value| match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    let mut writer = csv::Writer::from_writer(Vec::new());
    let fail = |error: csv::Error| error.to_string();
    writer
        .write_record([
            "pl_name",
            "pl_rade",
            "pl_bmasse",
            "pl_eqt",
            "pl_orbper",
            "hostname",
            "st_teff",
            "st_mass",
            "st_rad",
            "discoverymethod",
            "disc_year",
            "sy_dist",
        ])
        .map_err(fail)?;
    for planet in list(stellar, "/payload/planets") {
        writer
            .write_record([
                plain(&planet["id"]),
                plain(&planet["radius_earth"]),
                plain(&planet["mass_earth"]),
                plain(&planet["equilibrium_temp_k"]),
                plain(&planet["orbital_period_days"]),
                plain(&star["name"]),
                plain(&star["temperature_k"]),
                plain(&star["mass_solar"]),
                plain(&star["radius_solar"]),
                "ASTRA simulation".into(),
                String::new(),
                String::new(),
            ])
            .map_err(fail)?;
    }
    let bytes = writer.into_inner().map_err(|error| error.to_string())?;
    String::from_utf8(bytes).map_err(|error| error.to_string())
}
