//! Connections between any two projects.
//!
//! One reader per project turns its output into JSON, and one writer per
//! project turns JSON into its input. A policy says which values travel, with
//! which scale and limits. The pair of projects needs no other project.

use std::path::Path;

use serde_json::{json, Map, Value};

use crate::adapters;
use crate::contracts::{self, Result};

const SCALE_ROLLS: &str = "scale.rolls.v1";
const AEGIS_ANALYSIS: &str = "aegis.analysis.v1";
const LEVI_TRANSFER: &str = "levi.transfer.v1";

const POLICY_FIELDS: &[&str] = &[
    "policy_id",
    "description",
    "from",
    "to",
    "comparison",
    "template",
    "values",
];
const VALUE_FIELDS: &[&str] = &[
    "source", "reduce", "scale", "offset", "minimum", "maximum", "round", "target", "units",
];

/// A value that went from one project to the other.
#[derive(Debug, PartialEq)]
pub struct Moved {
    pub source: String,
    pub read: f64,
    pub target: String,
    pub written: f64,
    /// The policy limits changed the result.
    pub limited: bool,
}

/// Input for the target project, and the values that the policy moved into it.
#[derive(Debug)]
pub struct Linked {
    pub text: String,
    pub moved: Vec<Moved>,
}

/// Read the output of one project and write the input of another.
///
/// `seed` replaces the seed of the template, so a scenario can set it.
pub fn link(policy: &Value, input: &Path, seed: Option<u32>) -> Result<Linked> {
    known_fields(policy, POLICY_FIELDS, "the policy")?;
    let field = |name: &str| {
        policy[name]
            .as_str()
            .filter(|text| !text.is_empty())
            .ok_or_else(|| format!("the policy has no {name:?}"))
    };
    field("policy_id")?;
    field("description")?;
    let (from, to) = (field("from")?, field("to")?);
    if from == to {
        return Err(format!("a policy connects two projects, not {from} twice"));
    }
    let source = read_output(from, input, policy)?;
    let (mut document, moved) = apply(policy, &source)?;
    if let Some(seed) = seed {
        // EDEN keeps its seed among the simulation settings.
        let path = if to == "EDEN" {
            "/simulation/seed"
        } else {
            "/seed"
        };
        *document
            .pointer_mut(path)
            .ok_or_else(|| format!("the {to} template has no seed"))? = seed.into();
    }
    Ok(Linked {
        text: write_input(to, &document)?,
        moved,
    })
}

fn known_fields(value: &Value, known: &[&str], owner: &str) -> Result<()> {
    let fields = value
        .as_object()
        .ok_or_else(|| format!("{owner} must be a JSON object"))?;
    match fields.keys().find(|name| !known.contains(&name.as_str())) {
        Some(name) => Err(format!("{owner} has the unknown field {name:?}")),
        None => Ok(()),
    }
}

/// Output of a project as JSON.
pub fn read_output(project: &str, input: &Path, policy: &Value) -> Result<Value> {
    let schema = |name: &str| {
        let value = contracts::read_json(input)?;
        if value["schema"] == name {
            Ok(value)
        } else {
            Err(format!(
                "{}: expected {name}, got {}",
                input.display(),
                value["schema"]
            ))
        }
    };
    match project {
        "AEGIS" => schema(AEGIS_ANALYSIS),
        "ASTRA" => contracts::load(input, "nexus.stellar_system.v1"),
        "BEAM" => {
            let answer = contracts::read_json(input)?;
            if answer["gains"].is_array() {
                Ok(answer)
            } else {
                Err(format!("{}: BEAM answers have gains", input.display()))
            }
        }
        "EDEN" => adapters::eden_export_state(input),
        "ETHOS" if input.is_dir() => {
            let group = |side: &str| {
                policy["comparison"][side]
                    .as_str()
                    .ok_or_else(|| format!("the policy comparison has no {side:?}"))
            };
            adapters::ethos_export_profile(input, group("reference")?, group("target")?)
        }
        "ETHOS" => contracts::load(input, "nexus.semantic_culture_profile.v1"),
        "GAIA" => contracts::load(input, "nexus.habitability.v1"),
        "LEVI" => {
            let transfer = schema(LEVI_TRANSFER)?;
            if transfer["status"] == "ok" {
                Ok(transfer)
            } else {
                Err(format!("LEVI found no transfer: {}", transfer["status"]))
            }
        }
        "SCALE" => schema(SCALE_ROLLS),
        "SPARTAN" => adapters::spartan_snapshot(&contracts::read_text(input)?, None),
        other => Err(format!("{other:?} has no output that link can read")),
    }
}

fn apply(policy: &Value, source: &Value) -> Result<(Value, Vec<Moved>)> {
    let mut document = policy["template"].clone();
    let values = policy["values"]
        .as_array()
        .filter(|all| !all.is_empty())
        .ok_or("the policy moves no values")?;
    let mut moved: Vec<Moved> = Vec::new();
    for entry in values {
        known_fields(entry, VALUE_FIELDS, "a policy value")?;
        let pointer = |name: &str| {
            entry[name]
                .as_str()
                .filter(|path| path.starts_with('/'))
                .ok_or_else(|| {
                    format!(
                        "{name:?} must be a JSON pointer such as /a/0/b, got {}",
                        entry[name]
                    )
                })
        };
        let (from, to) = (pointer("source")?, pointer("target")?);
        let given = |name: &str, default: Option<f64>| match (&entry[name], default) {
            (Value::Null, Some(default)) => Ok(default),
            (value, _) => value
                .as_f64()
                .ok_or_else(|| format!("{to}: {name:?} must be a number, got {value}")),
        };
        let (minimum, maximum) = (given("minimum", None)?, given("maximum", None)?);
        if minimum > maximum {
            return Err(format!("{to}: the minimum is above the maximum"));
        }
        let read = select(source, from, &entry["reduce"])?;
        let exact = read * given("scale", Some(1.0))? + given("offset", Some(0.0))?;
        let mut written = exact.clamp(minimum, maximum);
        let round = match &entry["round"] {
            Value::Null => false,
            Value::Bool(round) => *round,
            other => return Err(format!("{to}: \"round\" must be a boolean, got {other}")),
        };
        if round {
            written = written.round();
        }
        if moved.iter().any(|known| known.target == to) {
            return Err(format!("the policy writes {to} twice"));
        }
        let slot = document
            .pointer_mut(to)
            .filter(|slot| slot.is_number())
            .ok_or_else(|| format!("the template has no number at {to}"))?;
        *slot = if round {
            json!(written as i64)
        } else {
            json!(written)
        };
        moved.push(Moved {
            source: from.into(),
            read,
            target: to.into(),
            written,
            limited: exact < minimum || exact > maximum,
        });
    }
    Ok((document, moved))
}

/// One number of a document. `*` stands for every item of a list or an object,
/// and then `reduce` says how the numbers become one. Null values do not count.
fn select(document: &Value, pointer: &str, reduce: &Value) -> Result<f64> {
    let mut found = vec![document];
    for part in pointer.split('/').skip(1) {
        let name = part.replace("~1", "/").replace("~0", "~");
        found = found
            .into_iter()
            .flat_map(|value| match value {
                Value::Array(items) if name == "*" => items.iter().collect(),
                Value::Object(fields) if name == "*" => fields.values().collect(),
                other => other
                    .pointer(&format!("/{part}"))
                    .into_iter()
                    .collect::<Vec<_>>(),
            })
            .collect();
    }
    found.retain(|value| !value.is_null());
    let total = found.len() as f64;
    if reduce == "count" {
        return Ok(total);
    }
    let numbers: Vec<f64> = found
        .iter()
        .map(|value| {
            value
                .as_f64()
                .ok_or_else(|| format!("{pointer} is not a number: {value}"))
        })
        .collect::<Result<_>>()?;
    if numbers.is_empty() {
        return Err(format!("the source has no number at {pointer}"));
    }
    match reduce.as_str() {
        None if reduce.is_null() && numbers.len() == 1 => Ok(numbers[0]),
        None if reduce.is_null() => Err(format!(
            "{pointer} has {total} numbers; add \"reduce\" to the policy"
        )),
        Some("mean") => Ok(numbers.iter().sum::<f64>() / total),
        Some("sum") => Ok(numbers.iter().sum()),
        Some("minimum") => Ok(numbers.iter().copied().fold(f64::INFINITY, f64::min)),
        Some("maximum") => Ok(numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        _ => Err(format!(
            "\"reduce\" must be count, mean, sum, minimum or maximum, got {reduce}"
        )),
    }
}

/// A document in the input format of a project.
fn write_input(project: &str, document: &Value) -> Result<String> {
    match project {
        // These programs read JSON and check it themselves.
        "AEGIS" | "ASTRA" | "BEAM" | "LEVI" => Ok(format!("{document:#}\n")),
        "EDEN" => toml(document),
        "GAIA" => catalog(document),
        "SCALE" => roll_arguments(document),
        "SPARTAN" => adapters::tactical_to_spartan_import(&json!({
            "schema": "nexus.tactical_state.v1",
            "producer": contracts::integration_producer(),
            "payload": document,
        })),
        "ETHOS" => Err("ETHOS reads texts, so it can only be the source of a link".into()),
        other => Err(format!("{other:?} has no input that link can write")),
    }
}

/// Tables of plain values, and tables inside them. EDEN needs nothing else.
fn toml(document: &Value) -> Result<String> {
    fn table(name: &str, fields: &Map<String, Value>, out: &mut String) -> Result<()> {
        if !name.is_empty() && fields.values().any(|value| !value.is_object()) {
            out.push_str(&format!("\n[{name}]\n"));
        }
        for (key, value) in fields.iter().filter(|(_, value)| !value.is_object()) {
            let text = match value {
                Value::String(text) => adapters::toml_string(text),
                Value::Number(_) | Value::Bool(_) => value.to_string(),
                _ => return Err(format!("{key:?} must be a number, a text or a boolean")),
            };
            out.push_str(&format!("{key} = {text}\n"));
        }
        for (key, value) in fields {
            if let Some(inner) = value.as_object() {
                let path = if name.is_empty() {
                    key.clone()
                } else {
                    format!("{name}.{key}")
                };
                table(&path, inner, out)?;
            }
        }
        Ok(())
    }
    let fields = document
        .as_object()
        .ok_or("the EDEN template must be a JSON object")?;
    let mut out = String::new();
    table("", fields, &mut out)?;
    Ok(out.trim_start().to_string())
}

/// A catalog with the NASA column names that GAIA reads.
fn catalog(document: &Value) -> Result<String> {
    let planets = document["planets"]
        .as_array()
        .filter(|all| !all.is_empty())
        .ok_or("the GAIA template has no planets")?;
    let columns: Vec<&String> = planets[0]
        .as_object()
        .ok_or("a GAIA planet must be a JSON object")?
        .keys()
        .collect();
    let mut writer = csv::Writer::from_writer(Vec::new());
    let fail = |error: csv::Error| error.to_string();
    writer.write_record(&columns).map_err(fail)?;
    for planet in planets {
        if planet.as_object().map(Map::len) != Some(columns.len()) {
            return Err("every GAIA planet needs the same columns".into());
        }
        let row = columns
            .iter()
            .map(|column| match &planet[column.as_str()] {
                Value::String(text) => Ok(text.clone()),
                Value::Number(number) => Ok(number.to_string()),
                other => Err(format!("column {column:?} cannot hold {other}")),
            })
            .collect::<Result<Vec<_>>>()?;
        writer.write_record(row).map_err(fail)?;
    }
    let bytes = writer.into_inner().map_err(|error| error.to_string())?;
    String::from_utf8(bytes).map_err(|error| error.to_string())
}

/// Arguments of `scale`, in one line: `roll --seed 42 losses=3d6-2`.
fn roll_arguments(document: &Value) -> Result<String> {
    let whole = |value: &Value, name: &str| {
        value[name]
            .as_i64()
            .ok_or_else(|| format!("{name:?} must be an integer, got {}", value[name]))
    };
    let rolls = document["rolls"]
        .as_object()
        .filter(|all| !all.is_empty())
        .ok_or("the SCALE template has no rolls")?;
    let mut out = format!("roll --seed {}", whole(document, "seed")?);
    for (name, roll) in rolls {
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return Err(format!("{name:?} is not a roll name of SCALE"));
        }
        let (dice, sides) = (whole(roll, "dice")?, whole(roll, "sides")?);
        if dice < 1 || sides < 1 {
            return Err(format!(
                "roll {name:?} needs at least one die with one side"
            ));
        }
        out.push_str(&format!(" {name}={dice}d{sides}"));
        match whole(roll, "modifier")? {
            0 => {}
            modifier => out.push_str(&format!("{modifier:+}")),
        }
    }
    Ok(out + "\n")
}
