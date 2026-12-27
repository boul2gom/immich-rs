use pretty_assertions::assert_eq;
use serde_json::{Value, json};
use xtask::client::ast::emit_client_module;
use xtask::client::openapi::extract_endpoints;
use xtask::common::spec::{base_type, is_nullable, upgrade_to_openapi_31, without_null};
use xtask::models::{build_model_index, build_models_ast};

/// Uses `properties` in a response `DTO`, in a request `DTO` and as optional query parameters.
fn spec_with_properties(properties: &Value) -> Value {
    let content = |schema: &str| {
        let schema_ref = format!("#/components/schemas/{schema}");
        json!({ "content": { "application/json": { "schema": { "$ref": schema_ref } } } })
    };
    let parameters: Vec<Value> = properties
        .as_object()
        .expect("properties")
        .iter()
        .map(|(name, schema)| json!({ "name": name, "in": "query", "required": false, "schema": schema }))
        .collect();
    json!({
        "openapi": "3.x",
        "info": { "title": "Test", "version": "1.0.0" },
        "paths": { "/things": {
            "get": {
                "operationId": "getThings", "tags": ["Things"], "parameters": parameters,
                "responses": { "200": content("ThingResponseDto") }
            },
            "patch": {
                "operationId": "updateThing", "tags": ["Things"], "requestBody": content("ThingUpdateDto"),
                "responses": { "200": content("ThingResponseDto") }
            }
        } },
        "components": { "schemas": {
            "ThingKind": { "type": "string", "enum": ["big", "small"] },
            "ThingOwner": { "type": "object", "required": ["name"], "properties": { "name": { "type": "string" } } },
            "ThingResponseDto": { "type": "object", "required": ["title", "kind"], "properties": properties },
            "ThingUpdateDto": { "type": "object", "required": ["title"], "properties": properties }
        } }
    })
}

struct Generated {
    models: String,
    client: String,
}

fn generate(mut spec: Value) -> Generated {
    upgrade_to_openapi_31(&mut spec).expect("upgrade_to_openapi_31 must succeed");
    let models = build_models_ast(&spec).expect("build_models_ast must succeed");
    let model_index = build_model_index(&spec, "v1.0.0").expect("build_model_index must succeed");
    let endpoints = extract_endpoints(&spec).expect("extract_endpoints must succeed");
    let client = syn::parse2(emit_client_module("things", &endpoints, &[], &model_index)).expect("valid client code");
    Generated {
        models: prettyplease::unparse(&models),
        client: prettyplease::unparse(&client),
    }
}

#[test]
fn the_same_schema_in_both_notations_generates_the_same_code() {
    let openapi_30 = generate(spec_with_properties(&json!({
        "title": { "type": "string", "nullable": true, "description": "Title", "minLength": 1, "pattern": "^a" },
        "takenAt": { "type": "string", "format": "date-time", "nullable": true },
        "batchId": { "type": "string", "format": "uuid", "nullable": true },
        "rating": {
            "type": "integer", "minimum": 0, "exclusiveMinimum": true, "maximum": 6, "exclusiveMaximum": true,
            "nullable": true
        },
        "ratio": { "type": "number", "nullable": true, "default": null },
        "tags": { "type": "array", "items": { "type": "string" }, "nullable": true },
        "config": { "type": "object", "additionalProperties": {}, "nullable": true, "description": "Config" },
        "kind": { "allOf": [{ "$ref": "#/components/schemas/ThingKind" }], "nullable": true },
        "owner": { "$ref": "#/components/schemas/ThingOwner", "nullable": true, "description": "Owner" },
        "note": { "type": "string", "nullable": false }
    })));
    let openapi_31 = generate(spec_with_properties(&json!({
        "title": { "type": ["string", "null"], "description": "Title", "minLength": 1, "pattern": "^a" },
        "takenAt": { "type": ["string", "null"], "format": "date-time" },
        "batchId": { "type": ["null", "string"], "format": "uuid" },
        "rating": { "type": ["integer", "null"], "exclusiveMinimum": 0, "exclusiveMaximum": 6 },
        "ratio": { "type": ["number", "null"], "default": null },
        "tags": { "type": ["array", "null"], "items": { "type": "string" } },
        "config": {
            "anyOf": [{ "type": "object", "additionalProperties": {} }, { "type": "null" }], "description": "Config"
        },
        "kind": { "anyOf": [{ "$ref": "#/components/schemas/ThingKind" }, { "type": "null" }] },
        "owner": {
            "anyOf": [{ "type": "null" }, { "$ref": "#/components/schemas/ThingOwner" }], "description": "Owner"
        },
        "note": { "type": "string" }
    })));

    assert_eq!(openapi_30.models, openapi_31.models);
    assert_eq!(openapi_30.client, openapi_31.client);

    // Equal outputs could both be wrong: the nullable fields must have a tri-state `_null` setter and real types.
    for setter in [
        "taken_at_null",
        "rating_null",
        "tags_null",
        "config_null",
        "kind_null",
        "owner_null",
    ] {
        assert!(openapi_31.models.contains(setter), "{setter}\n{}", openapi_31.models);
    }
    assert!(!openapi_31.models.contains("note_null"), "{}", openapi_31.models);
    // The integer the server returns is lenient, the one the caller sends keeps its bounds.
    assert!(
        openapi_31.models.contains("pub rating: Option<i64>"),
        "{}",
        openapi_31.models
    );
}

#[test]
fn nullable_query_parameters_keep_their_type() {
    let mut spec = spec_with_properties(&json!({
        "ids": { "type": ["array", "null"], "items": { "type": "string", "format": "uuid" } },
        "takenAfter": { "type": ["string", "null"], "format": "date-time" },
        "size": { "type": ["integer", "null"] },
        "kind": { "anyOf": [{ "$ref": "#/components/schemas/ThingKind" }, { "type": "null" }] }
    }));
    upgrade_to_openapi_31(&mut spec).expect("upgrade_to_openapi_31 must succeed");

    let endpoints = extract_endpoints(&spec).expect("extract_endpoints must succeed");
    let list = endpoints
        .iter()
        .find(|e| e.operation_id == "getThings")
        .expect("getThings");
    let mut types: Vec<_> = list
        .params
        .iter()
        .map(|p| (p.name.as_str(), p.rust_type.as_str(), p.is_array))
        .collect();
    types.sort_unstable();

    assert_eq!(
        types,
        [
            ("ids", "Vec<uuid::Uuid>", true),
            ("kind", "ThingKind", false),
            ("size", "i64", false),
            ("takenAfter", "chrono::DateTime<chrono::Utc>", false),
        ]
    );
}

#[test]
fn nullable_array_of_a_page_is_still_paginated() {
    let mut spec = spec_with_properties(&json!({ "page": { "type": "integer" } }));
    spec["components"]["schemas"]["ThingResponseDto"]["properties"] = json!({
        "hasNextPage": { "type": "boolean" },
        "items": { "type": ["array", "null"], "items": { "$ref": "#/components/schemas/ThingOwner" } }
    });

    let endpoints = extract_endpoints(&spec).expect("extract_endpoints must succeed");
    let list = endpoints
        .iter()
        .find(|e| e.operation_id == "getThings")
        .expect("getThings");
    let paginator = list.paginator.as_ref().expect("a paginator");

    assert_eq!(paginator.item_inner_type, "ThingOwner");
}

#[test]
fn unknown_null_shapes_are_errors_naming_the_schema() {
    let only_null = json!({ "type": "null" });
    let text = json!({ "type": "string" });
    let nullable_text = json!({ "type": ["string", "null"] });
    for unknown in [
        json!({ "type": ["string", "integer", "null"] }),
        json!({ "type": ["string", "integer"] }),
        json!({ "type": ["string"] }),
        json!({ "type": ["null", "null"] }),
        json!({ "type": "null" }),
        json!({ "type": "array", "items": only_null }),
        json!({ "oneOf": [text, only_null] }),
        json!({ "oneOf": [text, nullable_text] }),
        json!({ "allOf": [nullable_text] }),
        json!({ "anyOf": [text, { "type": "integer" }, only_null] }),
        json!({ "anyOf": [nullable_text, { "type": "integer" }] }),
        json!({ "anyOf": [text, { "type": "string", "nullable": true }] }),
        json!({ "anyOf": [only_null] }),
        json!({ "nullable": true }),
        json!({ "nullable": "yes", "type": "string" }),
        json!({ "nullable": true, "oneOf": [text, { "type": "integer" }] }),
        json!({ "nullable": true, "allOf": [{ "$ref": "#/a" }, { "$ref": "#/b" }] }),
        json!({ "nullable": true, "type": ["string", "null"] }),
    ] {
        let mut spec = json!({ "components": { "schemas": { "ThingDto": { "properties": { "bad": unknown } } } } });
        let error = upgrade_to_openapi_31(&mut spec)
            .expect_err(&format!("{unknown} must be an error"))
            .to_string();
        assert!(
            error.contains("/components/schemas/ThingDto/properties/bad"),
            "{unknown}: {error}"
        );
    }

    let mut spec = json!({ "paths": { "/things": { "get": { "parameters": [
        { "name": "bad", "schema": { "type": ["string", "integer"] } }
    ] } } } });
    let error = upgrade_to_openapi_31(&mut spec)
        .expect_err("a parameter must be checked")
        .to_string();
    assert!(error.contains("/things/get/parameters/0/schema"), "{error}");
}

#[test]
fn a_property_named_type_or_nullable_is_left_alone() {
    let spec = json!({ "components": { "schemas": {
        "nullable": { "type": "string" },
        "ThingDto": {
            "type": "object",
            "properties": {
                "type": { "type": "string", "enum": ["a"] },
                "nullable": true,
                "properties": { "type": "object", "properties": { "nullable": { "type": "boolean" } } }
            },
            "default": { "type": ["a", "b", "c"], "nullable": true }
        }
    } } });
    let mut upgraded = spec.clone();
    upgrade_to_openapi_31(&mut upgraded).expect("upgrade_to_openapi_31 must succeed");
    assert_eq!(upgraded, spec);

    let mut named = json!({ "components": { "schemas": { "ThingDto": { "properties": {
        "type": { "type": "string", "nullable": true }, "nullable": { "type": "integer", "nullable": true }
    } } } } });
    upgrade_to_openapi_31(&mut named).expect("upgrade_to_openapi_31 must succeed");
    assert_eq!(
        named["components"]["schemas"]["ThingDto"]["properties"],
        json!({ "type": { "type": ["string", "null"] }, "nullable": { "type": ["integer", "null"] } })
    );
}

#[test]
fn openapi_31_schemas_are_unchanged_by_the_upgrade() {
    let spec = spec_with_properties(&json!({
        "title": { "type": ["string", "null"], "description": "Title" },
        "rating": { "type": ["null", "integer"], "exclusiveMinimum": 0 },
        "owner": { "anyOf": [{ "$ref": "#/components/schemas/ThingOwner" }, { "type": "null" }] },
        "either": { "anyOf": [{ "type": "string" }, { "type": "integer" }] }
    }));
    let mut upgraded = spec.clone();
    upgrade_to_openapi_31(&mut upgraded).expect("upgrade_to_openapi_31 must succeed");

    assert_eq!(upgraded, spec);
}

#[test]
fn openapi_30_schemas_are_rewritten_with_their_siblings() {
    let reference = json!({ "$ref": "#/components/schemas/Owner" });
    let nullable_reference = json!({ "anyOf": [reference, { "type": "null" }], "description": "Owner" });
    for (openapi_30, openapi_31) in [
        (
            json!({ "type": "string", "nullable": true, "description": "Title" }),
            json!({ "type": ["string", "null"], "description": "Title" }),
        ),
        (
            json!({ "type": "string", "nullable": false }),
            json!({ "type": "string" }),
        ),
        (
            json!({ "$ref": "#/components/schemas/Owner", "nullable": true, "description": "Owner" }),
            nullable_reference.clone(),
        ),
        (
            json!({ "allOf": [reference], "nullable": true, "description": "Owner" }),
            nullable_reference,
        ),
        (
            json!({ "type": "integer", "minimum": 0, "exclusiveMinimum": true, "maximum": 9, "exclusiveMaximum": false }),
            json!({ "type": "integer", "exclusiveMinimum": 0, "maximum": 9 }),
        ),
    ] {
        let mut upgraded = openapi_30;
        upgrade_to_openapi_31(&mut upgraded).expect("upgrade_to_openapi_31 must succeed");
        assert_eq!(upgraded, openapi_31);
    }
}

#[test]
fn null_helpers_read_both_forms_and_ignore_plain_schemas() {
    let reference = json!({ "$ref": "#/components/schemas/Owner" });
    let nullable_reference = json!({ "anyOf": [{ "type": "null" }, reference] });
    let union = json!({ "anyOf": [{ "type": "string" }, { "type": "integer" }] });
    for (schema, expected_type, nullable) in [
        (json!({ "type": "string" }), Some("string"), false),
        (json!({ "type": ["string", "null"] }), Some("string"), true),
        (json!({ "type": ["null", "array"] }), Some("array"), true),
        (
            json!({ "anyOf": [{ "type": "object" }, { "type": "null" }] }),
            Some("object"),
            true,
        ),
        (nullable_reference.clone(), None, true),
        (reference.clone(), None, false),
        (union.clone(), None, false),
    ] {
        assert_eq!(
            (base_type(&schema), is_nullable(&schema)),
            (expected_type, nullable),
            "{schema}"
        );
    }
    assert_eq!(without_null(&nullable_reference), &reference);
    assert_eq!(without_null(&union), &union);
}

#[test]
fn nullable_body_or_response_is_an_error_naming_the_route() {
    let nullable = json!({ "anyOf": [{ "$ref": "#/components/schemas/ThingOwner" }, { "type": "null" }] });
    for (method, part) in [("patch", "/requestBody"), ("get", "/responses/200")] {
        let mut spec = spec_with_properties(&json!({}));
        let schema = format!("/paths/~1things/{method}{part}/content/application~1json/schema");
        *spec.pointer_mut(&schema).expect("the schema") = nullable.clone();

        let error = extract_endpoints(&spec)
            .expect_err("a nullable schema must be an error")
            .to_string();
        assert!(error.contains(&format!("{method} /things")), "{error}");
    }
}
