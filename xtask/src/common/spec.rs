use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

/// Keywords whose children are schemas indexed by name: there, `type` or `nullable` is a name like any other.
const NAMED_SCHEMAS: [&str; 3] = ["schemas", "properties", "patternProperties"];

/// Keywords holding data, never schemas.
const DATA: [&str; 5] = ["default", "enum", "const", "example", "examples"];

/// Loads the local `open-api/immich-openapi-specs.json` file, upgraded to the `OpenAPI` 3.1 notation.
///
/// # Errors
/// Returns an error if the file cannot be read, is not valid JSON, or uses a `null` notation the generator cannot read.
pub fn load_openapi_spec(workspace_root: &Path) -> Result<(Value, String)> {
    let spec_path = workspace_root.join("open-api/immich-openapi-specs.json");
    println!("[xtask] Reading OpenAPI spec from {}...", spec_path.display());
    let spec_json = std::fs::read_to_string(&spec_path).with_context(|| format!("reading {}", spec_path.display()))?;
    let mut spec: Value = serde_json::from_str(&spec_json).context("parsing OpenAPI spec")?;
    upgrade_to_openapi_31(&mut spec)?;
    let raw_ver = spec.pointer("/info/version").and_then(Value::as_str).unwrap_or("0.0.0");
    let tag = if raw_ver.starts_with('v') {
        raw_ver.to_string()
    } else {
        format!("v{raw_ver}")
    };
    Ok((spec, tag))
}

/// Fetches the spec from GitHub (unless `offline` is `true`) and loads it once into memory.
///
/// # Errors
/// Returns an error if the network request or JSON parsing fails.
pub fn resolve_spec(workspace_root: &Path, version: Option<&str>, offline: bool) -> Result<(Value, String)> {
    if offline {
        let (spec, local_ver) = load_openapi_spec(workspace_root)?;
        let resolved = version.map_or(local_ver, str::to_owned);
        println!("[xtask] Offline mode — using local spec ({resolved}).");
        return Ok((spec, resolved));
    }

    let (spec_changed, resolved_version) = crate::fetch_spec(version)?;
    if !spec_changed {
        println!("[xtask] Note: spec unchanged — regenerating anyway (codegen rules may have changed).");
    }

    let (spec, _) = load_openapi_spec(workspace_root)?;
    Ok((spec, resolved_version))
}

/// Rewrites the `OpenAPI` 3.0 schemas of `spec` in the 3.1 notation, the only one the generator reads, and checks
/// that every `null` is written in a form that [`is_nullable`] understands.
///
/// # Errors
/// Returns an error with the path of the first schema whose `null` notation is unknown.
pub fn upgrade_to_openapi_31(spec: &mut Value) -> Result<()> {
    visit_schemas(spec, "")
}

fn visit_schemas(node: &mut Value, path: &str) -> Result<()> {
    match node {
        Value::Object(map) => {
            for (key, child) in map.iter_mut().filter(|(key, _)| !DATA.contains(&key.as_str())) {
                let path = format!("{path}/{key}");
                match child {
                    Value::Object(named) if NAMED_SCHEMAS.contains(&key.as_str()) => {
                        for (name, schema) in named {
                            visit_schemas(schema, &format!("{path}/{name}"))?;
                        }
                    }
                    // The null choice is checked with its `anyOf`: anywhere else, `type: "null"` is an error.
                    Value::Array(choices) if key == "anyOf" => {
                        for (index, choice) in choices.iter_mut().enumerate().filter(|(_, c)| c["type"] != "null") {
                            visit_schemas(choice, &format!("{path}/{index}"))?;
                        }
                    }
                    _ => visit_schemas(child, &path)?,
                }
            }
            upgrade_openapi_30_schema(map, path)?;
            check_null_notation(map, path)
        }
        Value::Array(items) => items
            .iter_mut()
            .enumerate()
            .try_for_each(|(index, item)| visit_schemas(item, &format!("{path}/{index}"))),
        _ => Ok(()),
    }
}

/// The only code that knows `OpenAPI` 3.0: delete it, and its call, when no supported Immich version uses 3.0.
fn upgrade_openapi_30_schema(schema: &mut Map<String, Value>, path: &str) -> Result<()> {
    for (exclusive, bound) in [("exclusiveMinimum", "minimum"), ("exclusiveMaximum", "maximum")] {
        if let Some(is_exclusive) = schema.get(exclusive).and_then(Value::as_bool) {
            schema.remove(exclusive);
            if is_exclusive && let Some(value) = schema.remove(bound) {
                schema.insert(exclusive.to_string(), value);
            }
        }
    }

    match schema.remove("nullable") {
        None | Some(Value::Bool(false)) => return Ok(()),
        Some(Value::Bool(true)) => {}
        Some(other) => bail!("{path}: `nullable` must be a boolean, got {other}"),
    }
    if let Some(Value::String(base)) = schema.get("type") {
        let types = json!([base, "null"]);
        schema.insert("type".to_string(), types);
        return Ok(());
    }
    let reference = if let Some(reference) = schema.remove("$ref") {
        json!({ "$ref": reference })
    } else if let Some([only]) = schema.get("allOf").and_then(Value::as_array).map(Vec::as_slice)
        && only.get("$ref").is_some()
    {
        let only = only.clone();
        schema.remove("allOf");
        only
    } else {
        bail!("{path}: `nullable: true` is only supported next to a single `type` or a single reference");
    };
    if schema.contains_key("anyOf") {
        bail!("{path}: `nullable: true` is not supported next to both a reference and `anyOf`");
    }
    schema.insert("anyOf".to_string(), json!([reference, { "type": "null" }]));
    Ok(())
}

fn check_null_notation(schema: &Map<String, Value>, path: &str) -> Result<()> {
    if schema.get("type").is_some_and(|base| base == "null") {
        bail!("{path}: `type: \"null\"` is only supported as one of the two choices of an `anyOf`");
    }
    if let Some(Value::Array(types)) = schema.get("type")
        && non_null_type(types).is_none()
    {
        bail!(
            "{path}: a `type` list must be one type and \"null\", got {}",
            schema["type"]
        );
    }
    for keyword in ["oneOf", "allOf"] {
        let choices = schema.get(keyword).and_then(Value::as_array);
        if choices.is_some_and(|choices| choices.iter().any(accepts_null)) {
            bail!("{path}: `null` is not supported in `{keyword}`");
        }
    }
    if let Some(choices) = schema.get("anyOf").and_then(Value::as_array)
        && choices.iter().any(accepts_null)
        && non_null_choice(choices).is_none()
    {
        bail!("{path}: an `anyOf` with `null` must have exactly one other choice, which is not nullable");
    }
    Ok(())
}

/// The `T` of `[T, "null"]`, in either order.
fn non_null_type(types: &[Value]) -> Option<&str> {
    match types {
        [base, null] | [null, base] if null == "null" && base != "null" => base.as_str(),
        _ => None,
    }
}

/// The `T` of `[T, {type: "null"}]`, in either order.
fn non_null_choice(choices: &[Value]) -> Option<&Value> {
    match choices {
        [base, null] | [null, base] if null["type"] == "null" && !accepts_null(base) => Some(base),
        _ => None,
    }
}

fn accepts_null(schema: &Value) -> bool {
    schema["type"] == "null" || is_nullable(schema)
}

/// Whether the schema is `type: [T, "null"]` or `anyOf: [T, {type: "null"}]`.
#[must_use]
pub fn is_nullable(schema: &Value) -> bool {
    schema["type"]
        .as_array()
        .is_some_and(|types| non_null_type(types).is_some())
        || schema["anyOf"]
            .as_array()
            .is_some_and(|choices| non_null_choice(choices).is_some())
}

/// The `T` of `anyOf: [T, {type: "null"}]`, and any other schema as it is.
#[must_use]
pub fn without_null(schema: &Value) -> &Value {
    schema["anyOf"]
        .as_array()
        .and_then(|choices| non_null_choice(choices))
        .unwrap_or(schema)
}

/// The type of the schema, without `null`.
#[must_use]
pub fn base_type(schema: &Value) -> Option<&str> {
    match &without_null(schema)["type"] {
        Value::String(base) => Some(base),
        Value::Array(types) => non_null_type(types),
        _ => None,
    }
}
