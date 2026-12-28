use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::common::spec::{base_type, is_nullable, without_null};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamDef {
    pub description: Option<String>,
    pub name: String,
    pub in_: ParamLocation,
    pub required: bool,
    pub rust_type: String,
    pub is_array: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamLocation {
    Path,
    Query,
    Header,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    Json,
    FormUrlEncoded,
    Multipart,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyDef {
    pub rust_type: String,
    pub kind: BodyKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointDef {
    pub description: Option<String>,
    pub responses_docs: Vec<(String, String)>,
    pub operation_id: String,
    pub method: String,
    pub path: String,
    pub tags: Vec<String>,
    pub summary: Option<String>,
    pub params: Vec<ParamDef>,
    pub body: Option<BodyDef>,
    pub response_type: Option<String>,
    pub paginator: Option<crate::client::detect_pagination::PaginatorDef>,
    pub is_raw_response: bool,
    pub deprecated: bool,
    /// Immich version that deprecated the endpoint, as `SemVer` without the `v`.
    pub deprecated_since: Option<String>,
}

/// Reads the deprecation version from `x-immich-history`, completing short versions: `v3.3` gives `3.3.0`.
fn deprecated_since(op: &Value) -> Option<String> {
    let history = op.get("x-immich-history")?.as_array()?;
    let entry = history.iter().find(|entry| entry["state"] == "Deprecated")?;
    let version = entry["version"].as_str()?.trim_start_matches('v');
    let missing = 2_usize.saturating_sub(version.matches('.').count());
    Some(format!("{version}{}", ".0".repeat(missing)))
}

fn parse_param(p: &Value) -> Result<ParamDef> {
    let p_obj = p.as_object().context("Expected parameter to be an object")?;
    let in_str = p_obj["in"].as_str().context("Missing 'in' for parameter")?;
    let in_ = match in_str {
        "path" => ParamLocation::Path,
        "query" => ParamLocation::Query,
        "header" => ParamLocation::Header,
        _ => bail!("`{in_str}` parameter {} is not supported", p_obj["name"]),
    };
    let name = p_obj["name"]
        .as_str()
        .context("Missing 'name' for parameter")?
        .to_string();
    let required = p_obj
        .get("required")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let description = p_obj.get("description").and_then(|v| v.as_str()).map(String::from);

    let schema = &p_obj["schema"];
    check_schema(schema).with_context(|| format!("parameter `{name}`"))?;
    let (mut rust_type, is_array) = resolve_rust_type(schema);
    if is_array {
        rust_type = format!("Vec<{rust_type}>");
    }

    Ok(ParamDef {
        description,
        name,
        in_,
        required,
        rust_type,
        is_array,
    })
}

/// Refuses the schemas that [`resolve_rust_type`] would silently turn into another type.
fn check_schema(schema: &Value) -> Result<()> {
    let base = without_null(schema);
    if base.get("$ref").is_some() {
        return Ok(());
    }
    if let Some(keyword) = ["oneOf", "allOf", "anyOf"]
        .into_iter()
        .find(|key| base.get(key).is_some())
    {
        bail!("an inline `{keyword}` is not supported: {schema}");
    }
    match base_type(base) {
        Some("string" | "integer" | "number" | "boolean") => Ok(()),
        Some("object") if base.get("properties").is_none() => Ok(()),
        Some("array") => {
            let items = &base["items"];
            if is_nullable(items) || base_type(items) == Some("array") {
                bail!("a list of lists or of nullable items is not supported: {schema}");
            }
            check_schema(items)
        }
        _ => bail!("this inline schema is not supported: {schema}"),
    }
}

/// Checks that every `{name}` of a path is a whole segment and a declared parameter.
fn check_path(path: &str, params: &[ParamDef]) -> Result<()> {
    for segment in path.split('/').filter(|segment| segment.contains(['{', '}'])) {
        let name = segment.strip_prefix('{').and_then(|rest| rest.strip_suffix('}'));
        let is_declared = |name| params.iter().any(|p| p.in_ == ParamLocation::Path && p.name == name);
        if !name.is_some_and(is_declared) {
            bail!("`{segment}` is not a declared path parameter");
        }
    }
    Ok(())
}

#[doc(hidden)]
#[allow(clippy::too_many_lines)]
pub fn extract_endpoints(spec: &Value) -> Result<Vec<EndpointDef>> {
    let mut endpoints = Vec::new();
    let paths = spec["paths"]
        .as_object()
        .context("Missing 'paths' object in OpenAPI spec")?;

    for (path, methods) in paths {
        let methods_obj = methods.as_object().context("Expected object for path methods")?;

        let mut path_level_params = Vec::new();
        if let Some(parameters) = methods_obj.get("parameters").and_then(|v| v.as_array()) {
            for p in parameters {
                path_level_params.push(parse_param(p).with_context(|| format!("cannot read a parameter of {path}"))?);
            }
        }

        for (method, op) in methods_obj {
            if method == "parameters" {
                continue;
            }

            let operation_id = op["operationId"]
                .as_str()
                .with_context(|| format!("Missing operationId in {method} {path}"))?
                .to_string();
            let tags = op["tags"].as_array().map_or_default(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .map(std::string::ToString::to_string)
                    .collect()
            });
            let summary = op["summary"].as_str().map(String::from);
            let description = op["description"].as_str().map(String::from);

            let mut params = path_level_params.clone();
            if let Some(parameters) = op["parameters"].as_array() {
                for p in parameters {
                    let parsed = parse_param(p).with_context(|| format!("{method} {path}: cannot read a parameter"))?;
                    if let Some(existing) = params
                        .iter_mut()
                        .find(|ep| ep.name == parsed.name && ep.in_ == parsed.in_)
                    {
                        *existing = parsed;
                    } else {
                        params.push(parsed);
                    }
                }
            }
            check_path(path, &params).with_context(|| format!("{method} {path}: cannot build the URL"))?;

            // Body
            let mut body = None;
            if let Some(request_body) = op.get("requestBody")
                && let Some(content) = request_body.get("content").and_then(|c| c.as_object())
            {
                if content.values().any(|media| is_nullable(&media["schema"])) {
                    bail!("{method} {path}: a nullable request body is not supported");
                }
                if let Some(json) = content.get("application/json") {
                    let schema = &json["schema"];
                    check_schema(schema).with_context(|| format!("{method} {path}: cannot read the request body"))?;
                    let (rust_type, _) = resolve_rust_type(schema);
                    body = Some(BodyDef {
                        rust_type,
                        kind: BodyKind::Json,
                    });
                } else if let Some(form_url) = content.get("application/x-www-form-urlencoded") {
                    let schema = &form_url["schema"];
                    let (rust_type, _) = resolve_rust_type(schema);
                    body = Some(BodyDef {
                        rust_type,
                        kind: BodyKind::FormUrlEncoded,
                    });
                } else if let Some(multipart) = content.get("multipart/form-data") {
                    let schema = &multipart["schema"];
                    let (rust_type, _) = resolve_rust_type(schema);
                    body = Some(BodyDef {
                        rust_type,
                        kind: BodyKind::Multipart,
                    });
                } else {
                    let names: Vec<_> = content.keys().collect();
                    bail!("{method} {path}: request content type {names:?} is not supported");
                }
            }

            // Responses docs
            let mut responses_docs = Vec::new();
            if let Some(responses) = op.get("responses").and_then(|r| r.as_object()) {
                for (code, resp) in responses {
                    let desc = resp
                        .get("description")
                        .and_then(|d| d.as_str())
                        .unwrap_or_default()
                        .to_string();
                    responses_docs.push((code.clone(), desc));
                }
            }

            // Response (find 200/201/202 success)
            let mut response_type = None;
            let mut paginator = None;
            let mut is_raw_response = false;
            if let Some(responses) = op.get("responses").and_then(|r| r.as_object()) {
                let success = responses
                    .get("200")
                    .or_else(|| responses.get("201"))
                    .or_else(|| responses.get("202"));
                if let Some(resp) = success {
                    if let Some(content) = resp.get("content").and_then(|c| c.as_object()) {
                        if let Some(json) = content.get("application/json") {
                            let schema = &json["schema"];
                            if is_nullable(schema) {
                                bail!("{method} {path}: a nullable response is not supported");
                            }
                            check_schema(schema)
                                .with_context(|| format!("{method} {path}: cannot read the response"))?;
                            let (rt, is_arr) = resolve_rust_type(schema);
                            if is_arr {
                                response_type = Some(format!("Vec<{rt}>"));
                            } else {
                                response_type = Some(rt);
                            }

                            paginator = crate::client::detect_pagination::detect_paginator(op, schema, spec);
                        } else if !content.is_empty() {
                            response_type = Some("crate::ByteStream".to_string());
                            is_raw_response = true;
                        }
                    } else if operation_id == "getSyncStream" || path.ends_with("/stream") {
                        response_type = Some("crate::ByteStream".to_string());
                        is_raw_response = true;
                    }
                }
            }

            endpoints.push(EndpointDef {
                description,
                responses_docs,
                operation_id,
                method: method.clone(),
                path: path.clone(),
                tags,
                summary,
                params,
                body,
                response_type,
                paginator,
                is_raw_response,
                deprecated: op
                    .get("deprecated")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
                deprecated_since: deprecated_since(op),
            });
        }
    }

    Ok(endpoints)
}

#[must_use]
#[doc(hidden)]
pub fn resolve_rust_type(schema: &Value) -> (String, bool) {
    let schema = without_null(schema);
    if let Some(ref_str) = schema.get("$ref").and_then(|v| v.as_str()) {
        let name = ref_str.split('/').next_back().unwrap_or(ref_str);
        let rust_name = crate::common::naming::rename_type(name);
        return (rust_name, false);
    }

    let type_str = base_type(schema).unwrap_or("object");
    match type_str {
        "string" => {
            if schema.get("format").and_then(|v| v.as_str()) == Some("binary") {
                ("reqwest::Body".to_string(), false)
            } else if schema.get("format").and_then(|v| v.as_str()) == Some("date-time") {
                ("chrono::DateTime<chrono::Utc>".to_string(), false)
            } else if schema.get("format").and_then(|v| v.as_str()) == Some("uuid") {
                ("uuid::Uuid".to_string(), false)
            } else {
                ("String".to_string(), false)
            }
        }
        "integer" => ("i64".to_string(), false),
        "number" => ("f64".to_string(), false),
        "boolean" => ("bool".to_string(), false),
        "array" => {
            let items = &schema["items"];
            let (inner, _) = resolve_rust_type(items);
            (inner, true)
        }
        _ => ("serde_json::Value".to_string(), false),
    }
}
