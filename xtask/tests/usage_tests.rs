use std::collections::HashMap;

use pretty_assertions::assert_eq;
use quote::ToTokens;
use serde_json::{Value, json};
use xtask::models::build_models_ast;
use xtask::models::usage::{SchemaUsage, integer_enum_constants, relax_lenient_integers};

fn rating() -> Value {
    json!({ "type": "integer", "minimum": 1, "maximum": 5 })
}

fn rated_schema() -> Value {
    json!({ "type": "object", "required": ["rating"], "properties": { "rating": rating() } })
}

fn json_content(schema: &str) -> Value {
    json!({ "content": { "application/json": { "schema": { "$ref": format!("#/components/schemas/{schema}") } } } })
}

fn sample_spec() -> Value {
    let mut out = rated_schema();
    out["properties"]["nested"] = json!({ "$ref": "#/components/schemas/Nested" });
    out["properties"]["inline"] = json!({
        "type": "object",
        "required": ["ratings"],
        "properties": { "ratings": { "type": "array", "items": rating() } }
    });

    json!({
        "openapi": "3.0.0",
        "info": { "title": "Test", "version": "1.0.0" },
        "paths": {
            "/items": {
                "parameters": [
                    { "in": "query", "name": "shared", "schema": { "$ref": "#/components/schemas/PathParam" } }
                ],
                "get": {
                    "parameters": [
                        { "in": "query", "name": "level", "schema": { "$ref": "#/components/schemas/StrictLevel" } }
                    ],
                    "responses": { "200": json_content("Out") }
                },
                "post": { "requestBody": json_content("In"), "responses": {} },
                "patch": { "requestBody": json_content("Edit"), "responses": {} },
                "put": { "requestBody": json_content("Both"), "responses": { "200": json_content("Both") } }
            }
        },
        "components": {
            "schemas": {
                "Out": out,
                "Nested": rated_schema(),
                "In": rated_schema(),
                "Edit": rated_schema(),
                "Both": rated_schema(),
                "Orphan": rated_schema(),
                "PathParam": { "type": "integer", "minimum": 1 },
                "StrictLevel": { "type": "integer", "enum": [1, 2] },
                "ResolutionDto": { "type": "integer", "enum": [480, 720] },
                "NamedLevel": { "type": "integer", "enum": [1, 2], "x-enum-varnames": ["FeatureLevel", "Passkeys"] }
            }
        }
    })
}

fn field_type(file: &syn::File, struct_name: &str, field_name: &str) -> String {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(s) if s.ident == struct_name => s
                .fields
                .iter()
                .find(|f| f.ident.as_ref().is_some_and(|i| i == field_name))
                .map(|f| f.ty.to_token_stream().to_string().replace(' ', "")),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{struct_name}.{field_name} must be generated"))
}

#[test]
fn schema_usage_is_strict_only_for_schemas_never_returned() {
    let usage = SchemaUsage::from_spec(&sample_spec());

    assert!(
        !usage.is_strict("Out") && !usage.is_strict("Nested") && !usage.is_strict("Both") && !usage.is_strict("Orphan")
    );
    assert!(usage.is_strict("In") && usage.is_strict("Edit"));
}

#[test]
fn schema_usage_is_update_only_for_put_and_patch_bodies() {
    let usage = SchemaUsage::from_spec(&sample_spec());

    assert!(usage.is_update("Edit") && usage.is_update("Both") && !usage.is_update("In"));
    assert!(!usage.is_update("PathParam"));
}

#[test]
fn schema_usage_counts_operation_and_path_level_parameters_as_request() {
    let usage = SchemaUsage::from_spec(&sample_spec());

    assert!(usage.is_request("StrictLevel") && usage.is_request("PathParam") && usage.is_request("Both"));
    assert!(!usage.is_request("Out") && !usage.is_request("Orphan"));
}

#[test]
fn schema_usage_follows_recursive_references_without_looping() {
    let mut spec = sample_spec();
    spec["components"]["schemas"]["Nested"]["properties"]["parent"] = json!({ "$ref": "#/components/schemas/Out" });
    spec["components"]["schemas"]["In"]["properties"]["child"] = json!({ "$ref": "#/components/schemas/Edit" });
    spec["components"]["schemas"]["Edit"]["properties"]["parent"] = json!({ "$ref": "#/components/schemas/In" });

    let usage = SchemaUsage::from_spec(&spec);

    assert!(usage.is_update("In") && usage.is_strict("In") && !usage.is_strict("Nested"));
}

#[test]
fn relax_lenient_integers_strips_every_constraint_from_lenient_schemas_only() {
    let bounded = json!({
        "type": "integer", "minimum": 0, "maximum": 9, "exclusiveMinimum": true, "exclusiveMaximum": true,
        "enum": [1, 2], "format": "uint8", "nullable": true
    });
    let number = json!({ "type": "number", "minimum": 0, "maximum": 1 });
    let mut spec = sample_spec();
    for name in ["Orphan", "In"] {
        spec["components"]["schemas"][name] =
            json!({ "type": "object", "properties": { "count": bounded, "ratio": number } });
    }
    let usage = SchemaUsage::from_spec(&spec);
    let mut schemas = spec["components"]["schemas"].clone();

    relax_lenient_integers(&mut schemas, &usage);

    assert_eq!(
        schemas["Orphan"]["properties"],
        json!({ "count": { "type": "integer", "nullable": true }, "ratio": number })
    );
    assert_eq!(schemas["In"], spec["components"]["schemas"]["In"]);
}

#[test]
fn generated_integers_are_lenient_unless_schema_is_request_only() {
    let file = build_models_ast(&sample_spec()).expect("build_models_ast must succeed");

    for lenient in ["Out", "Nested", "Both", "Orphan"] {
        assert_eq!(field_type(&file, lenient, "rating"), "i64", "{lenient}.rating");
    }
    assert_eq!(field_type(&file, "OutInline", "ratings"), "Vec<i64>");
    for strict in ["In", "Edit"] {
        assert_eq!(
            field_type(&file, strict, "rating"),
            "::std::num::NonZeroU64",
            "{strict}.rating"
        );
    }
}

#[test]
fn integer_format_narrows_request_only_schemas_and_never_responses() {
    let mut spec = sample_spec();
    let sized = json!({ "type": "object", "required": ["width", "level"], "properties": {
        "width": { "type": "integer", "format": "int32" },
        "level": { "type": "integer", "format": "uint8" }
    } });
    for name in ["Out", "In"] {
        spec["components"]["schemas"][name] = sized.clone();
    }
    let file = build_models_ast(&spec).expect("build_models_ast must succeed");
    let types = |name: &str| ["width", "level"].map(|field| field_type(&file, name, field));

    assert_eq!(types("Out"), ["i64", "i64"]);
    assert_eq!(types("In"), ["i32", "u8"]);
}

#[test]
fn integer_enum_constants_are_valid_identifiers_for_negative_values_and_leading_digits() {
    let mut spec = sample_spec();
    spec["components"]["schemas"] = json!({
        "RatingDto": { "type": "integer", "enum": [-1, 1] },
        "QualityDto": { "type": "integer", "enum": [480, -1], "x-enum-varnames": ["480p", "Original"] }
    });

    assert_eq!(
        integer_enum_constants(&spec, &SchemaUsage::from_spec(&spec)),
        HashMap::from([
            (
                "RatingDto".to_string(),
                vec![("VALUE_MINUS_1".to_string(), -1), ("VALUE_1".to_string(), 1)]
            ),
            (
                "QualityDto".to_string(),
                vec![("VALUE_480P".to_string(), 480), ("ORIGINAL".to_string(), -1)]
            ),
        ])
    );
}

#[test]
fn integer_enum_constants_use_varnames_or_values_and_skip_strict_schemas() {
    let spec = sample_spec();

    assert_eq!(
        integer_enum_constants(&spec, &SchemaUsage::from_spec(&spec)),
        HashMap::from([
            (
                "ResolutionDto".to_string(),
                vec![("VALUE_480".to_string(), 480), ("VALUE_720".to_string(), 720)]
            ),
            (
                "NamedLevel".to_string(),
                vec![("FEATURE_LEVEL".to_string(), 1), ("PASSKEYS".to_string(), 2)]
            ),
        ])
    );
}

#[test]
fn generated_integer_enum_constants_follow_renamed_types() {
    let file = build_models_ast(&sample_spec()).expect("build_models_ast must succeed");
    let rendered = prettyplease::unparse(&file);

    assert!(rendered.contains("impl ResolutionDTO {"), "{rendered}");
    assert!(
        rendered.contains("pub const VALUE_480: Self = Self(480);"),
        "{rendered}"
    );
    assert!(rendered.contains("pub const PASSKEYS: Self = Self(2);"), "{rendered}");
}
