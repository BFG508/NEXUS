//! Validator for the JSON Schema keywords that the NEXUS contracts use.
//!
//! An unknown keyword is an error, so a contract cannot rely on a rule that
//! this validator would skip.

use serde_json::{Map, Value};

const ANNOTATIONS: [&str; 4] = ["$schema", "$id", "title", "description"];

/// Return one message per violation, each with the JSON path of the value.
pub fn violations(schema: &Value, value: &Value) -> Vec<String> {
    let mut found = Vec::new();
    check(schema, value, "$", &mut found);
    found
}

fn check(schema: &Value, value: &Value, path: &str, found: &mut Vec<String>) {
    let Some(rules) = schema.as_object() else {
        found.push(format!("{path}: the schema is not an object"));
        return;
    };
    if let Some(expected) = rules.get("type") {
        if !matches_type(expected, value) {
            found.push(format!("{path}: expected {expected}, got {value}"));
            return;
        }
    }
    for (keyword, rule) in rules {
        match keyword.as_str() {
            "type" | "properties" | "additionalProperties" => {}
            "const" => {
                if rule != value {
                    found.push(format!("{path}: expected {rule}, got {value}"));
                }
            }
            "enum" => {
                if !rule.as_array().is_some_and(|all| all.contains(value)) {
                    found.push(format!("{path}: {value} is not one of {rule}"));
                }
            }
            "required" => check_required(rule, value, path, found),
            "items" => {
                for (index, item) in value.as_array().into_iter().flatten().enumerate() {
                    check(rule, item, &format!("{path}[{index}]"), found);
                }
            }
            "minLength" => {
                if let (Some(text), Some(limit)) = (value.as_str(), rule.as_u64()) {
                    if (text.trim().chars().count() as u64) < limit {
                        found.push(format!("{path}: the text is empty"));
                    }
                }
            }
            "minimum" => compare(rule, value, path, "at least", |v, l| v >= l, found),
            "maximum" => compare(rule, value, path, "at most", |v, l| v <= l, found),
            "exclusiveMinimum" => compare(rule, value, path, "greater than", |v, l| v > l, found),
            "exclusiveMaximum" => compare(rule, value, path, "less than", |v, l| v < l, found),
            other if ANNOTATIONS.contains(&other) => {}
            other => found.push(format!("{path}: unsupported schema keyword {other:?}")),
        }
    }
    if let Some(object) = value.as_object() {
        check_properties(rules, object, path, found);
    }
}

fn check_required(rule: &Value, value: &Value, path: &str, found: &mut Vec<String>) {
    let Some(object) = value.as_object() else {
        return;
    };
    for name in rule
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !object.contains_key(name) {
            found.push(format!("{path}: missing field {name:?}"));
        }
    }
}

fn check_properties(
    rules: &Map<String, Value>,
    object: &Map<String, Value>,
    path: &str,
    found: &mut Vec<String>,
) {
    let declared = rules.get("properties").and_then(Value::as_object);
    for (name, value) in object {
        match declared.and_then(|all| all.get(name)) {
            Some(rule) => check(rule, value, &format!("{path}.{name}"), found),
            None if rules.get("additionalProperties") == Some(&Value::Bool(false)) => {
                found.push(format!("{path}: unknown field {name:?}"));
            }
            None => {}
        }
    }
}

fn matches_type(expected: &Value, value: &Value) -> bool {
    match expected {
        Value::String(name) => match name.as_str() {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "null" => value.is_null(),
            "number" => value.is_number(),
            "integer" => {
                value.is_i64()
                    || value.is_u64()
                    || value.as_f64().is_some_and(|number| number.fract() == 0.0)
            }
            _ => false,
        },
        Value::Array(names) => names.iter().any(|name| matches_type(name, value)),
        _ => false,
    }
}

fn compare(
    rule: &Value,
    value: &Value,
    path: &str,
    relation: &str,
    accept: fn(f64, f64) -> bool,
    found: &mut Vec<String>,
) {
    if let (Some(number), Some(limit)) = (value.as_f64(), rule.as_f64()) {
        if !accept(number, limit) {
            found.push(format!("{path}: {number} must be {relation} {limit}"));
        }
    }
}
