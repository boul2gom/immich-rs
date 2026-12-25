//! Classifies `OpenAPI` schemas by the side of the API they travel on, and relaxes what the server may return.

use heck::ToShoutySnakeCase;
use serde_json::Value;

use super::openapi::collect_refs;
use super::{HashMap, HashSet};
use crate::common::spec::base_type;

/// Schemas reachable (following `$ref`s) from each side of the API, by original `OpenAPI` name.
#[derive(Debug)]
pub struct SchemaUsage {
    request: HashSet<String>,
    update: HashSet<String>,
    response: HashSet<String>,
}

impl SchemaUsage {
    #[must_use]
    pub fn from_spec(spec: &Value) -> Self {
        let mut request = Vec::new();
        let mut update = Vec::new();
        let mut response = Vec::new();

        let path_items = spec.get("paths").and_then(Value::as_object);
        for path_item in path_items.into_iter().flat_map(|paths| paths.values()) {
            request.extend(path_item.get("parameters"));
            for (method, op) in path_item.as_object().into_iter().flatten() {
                let body = op.get("requestBody");
                request.extend(op.get("parameters"));
                request.extend(body);
                if matches!(method.as_str(), "put" | "patch") {
                    update.extend(body);
                }
                response.extend(op.get("responses"));
            }
        }

        Self {
            request: reachable_schemas(spec, request),
            update: reachable_schemas(spec, update),
            response: reachable_schemas(spec, response),
        }
    }

    /// Whether the schema is sent in a request body or parameter.
    #[must_use]
    pub fn is_request(&self, schema: &str) -> bool {
        self.request.contains(schema)
    }

    /// Whether the schema is sent in a `PUT` or `PATCH` body.
    #[must_use]
    pub fn is_update(&self, schema: &str) -> bool {
        self.update.contains(schema)
    }

    /// Whether the schema is sent in requests and never returned by the server.
    #[must_use]
    pub fn is_strict(&self, schema: &str) -> bool {
        self.is_request(schema) && !self.response.contains(schema)
    }
}

fn reachable_schemas<'a>(spec: &'a Value, mut pending: Vec<&'a Value>) -> HashSet<String> {
    let mut reachable = HashSet::new();
    while let Some(node) = pending.pop() {
        let mut refs = HashMap::new();
        collect_refs(node, &HashSet::new(), &mut refs);
        for name in refs.into_keys() {
            if !reachable.contains(&name) {
                pending.extend(spec["components"]["schemas"].get(&name));
                reachable.insert(name);
            }
        }
    }
    reachable
}

/// Removes bounds, enumerated values and `format` (which narrows the type to `i32`, `u8`...) from every integer
/// the server may return, inline sub-schemas included, so that one unexpected number does not fail the whole response.
pub fn relax_lenient_integers(schemas: &mut Value, usage: &SchemaUsage) {
    for (name, schema) in schemas.as_object_mut().into_iter().flatten() {
        if !usage.is_strict(name) {
            relax_integers(schema);
        }
    }
}

fn relax_integers(node: &mut Value) {
    let is_integer = base_type(node) == Some("integer");
    match node {
        Value::Object(map) => {
            if is_integer {
                for constraint in [
                    "minimum",
                    "maximum",
                    "exclusiveMinimum",
                    "exclusiveMaximum",
                    "enum",
                    "format",
                ] {
                    map.remove(constraint);
                }
            }
            map.values_mut().for_each(relax_integers);
        }
        Value::Array(items) => items.iter_mut().for_each(relax_integers),
        _ => {}
    }
}

/// Lists the `(constant name, value)` pairs of each integer enumeration that [`relax_lenient_integers`] opens up.
#[must_use]
pub fn integer_enum_constants(spec: &Value, usage: &SchemaUsage) -> HashMap<String, Vec<(String, i64)>> {
    let schemas = spec.pointer("/components/schemas").and_then(Value::as_object);

    schemas
        .into_iter()
        .flatten()
        .filter(|(name, schema)| base_type(schema) == Some("integer") && !usage.is_strict(name))
        .filter_map(|(name, schema)| {
            let constants = schema["enum"]
                .as_array()?
                .iter()
                .enumerate()
                .filter_map(|(index, value)| {
                    let value = value.as_i64()?;
                    Some((
                        integer_constant_name(schema["x-enum-varnames"][index].as_str(), value),
                        value,
                    ))
                })
                .collect();
            Some((name.clone(), constants))
        })
        .collect()
}

/// `VALUE_` keeps a name starting with a digit a valid Rust identifier.
fn integer_constant_name(varname: Option<&str>, value: i64) -> String {
    let name = varname.map_or_else(
        || value.to_string().replace('-', "MINUS_"),
        ToShoutySnakeCase::to_shouty_snake_case,
    );
    if varname.is_none() || name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("VALUE_{name}")
    } else {
        name
    }
}
